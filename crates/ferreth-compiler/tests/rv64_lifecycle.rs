#![cfg(any(target_os = "macos", target_os = "linux"))]

use alloy_primitives::U256;
use ferreth_compiler::{
    orchestrator::execute_guest_evm_bytecode_with_initial_stack, rv64::guest::GuestExecutionStatus,
};
use GuestExecutionStatus::{GuestException, Normal};

struct Frame<'a> {
    name: &'static str,
    code: &'a [u8],
    initial_stack: &'a [U256],
    gas_limit: u64,
    stack: &'a [U256],
    status: GuestExecutionStatus,
    exception_code: u64,
    remaining_gas: u64,
    gas_used: u64,
    // Opcode body, guest termination, and total.
    instructions: [u64; 3],
}

#[test]
fn independent_frames_release_native_workers() {
    // RF-037 supplied the semantic fixtures and the original Phase 3B
    // registry-observations.tsv supplied the exact RV64 counts.
    let high = U256::from_limbs([17, 0, 11, 7]);
    let cases = [
        Frame {
            name: "empty",
            code: &[],
            initial_stack: &[],
            gas_limit: 0,
            stack: &[],
            status: Normal,
            exception_code: 0,
            remaining_gas: 0,
            gas_used: 0,
            instructions: [0, 9, 9],
        },
        Frame {
            name: "gas-pair-stop",
            code: &[0x5a, 0x5a, 0x00],
            initial_stack: &[high],
            gas_limit: 10,
            stack: &[high, U256::from(8), U256::from(6)],
            status: Normal,
            exception_code: 0,
            remaining_gas: 6,
            gas_used: 4,
            instructions: [35, 9, 44],
        },
        Frame {
            name: "gas-prefix-oog",
            code: &[0x5a; 46],
            initial_stack: &[],
            gas_limit: 5,
            stack: &[U256::from(3), U256::ONE],
            status: GuestException,
            exception_code: 3,
            remaining_gas: 0,
            gas_used: 5,
            instructions: [40, 10, 50],
        },
    ];
    let frames = if std::env::var_os("FERRETH_AUD002_ENDURANCE").is_some() {
        5_000
    } else {
        12
    };
    // Keep this as the only test in this binary. The process-wide count includes
    // the test harness, so compare samples taken on the same test thread.
    let baseline = native_threads();

    for frame in 1..=frames {
        let case = &cases[(frame - 1) % cases.len()];
        let name = case.name;
        // The production entry point owns a fresh executor and drops it on return.
        let result = execute_guest_evm_bytecode_with_initial_stack(
            case.code,
            case.initial_stack,
            case.gas_limit,
        )
        .unwrap_or_else(|err| panic!("frame {frame} ({name}): {err}"));
        let guest = result.guest_result();
        assert_eq!(guest.stack(), case.stack, "frame {frame} ({name}) stack");
        assert_eq!(guest.status(), case.status, "frame {frame} ({name}) status");
        assert_eq!(
            guest.exception_code(),
            case.exception_code,
            "frame {frame} ({name}) exception code"
        );
        assert_eq!(
            (guest.gas_limit(), guest.remaining_gas(), guest.gas_used()),
            (case.gas_limit, case.remaining_gas, case.gas_used),
            "frame {frame} ({name}) gas (limit, remaining, used)"
        );

        let metrics = result.instruction_metrics();
        assert_eq!(
            [
                metrics.opcode_body(),
                metrics.guest_termination(),
                metrics.total()
            ],
            case.instructions,
            "frame {frame} ({name}) RV64 instructions (body, termination, total)"
        );
        assert_eq!(
            native_threads(),
            baseline,
            "native thread count after frame {frame} ({name})"
        );
    }
    println!("completed {frames} independent frames at {baseline} native threads");
}

#[cfg(target_os = "linux")]
fn native_threads() -> i32 {
    let status = std::fs::read_to_string("/proc/self/status").expect("read process status");
    status
        .lines()
        .find_map(|line| line.strip_prefix("Threads:"))
        .expect("process thread count")
        .trim()
        .parse()
        .expect("numeric process thread count")
}

#[cfg(target_os = "macos")]
fn native_threads() -> i32 {
    use std::{ffi::c_void, mem::size_of_val};

    // Darwin's proc_taskinfo layout, also used by the RF-037 supervisor.
    #[repr(C)]
    #[derive(Default)]
    struct ProcTaskInfo {
        sizes_and_times: [u64; 6],
        policy_and_counters: [i32; 9],
        thread_count: i32,
        running_and_priority: [i32; 2],
    }

    #[link(name = "proc")]
    unsafe extern "C" {
        fn proc_pidinfo(pid: i32, flavor: i32, arg: u64, buffer: *mut c_void, size: i32) -> i32;
    }

    const PROC_PIDTASKINFO: i32 = 4;
    let mut info = ProcTaskInfo::default();
    let size = size_of_val(&info) as i32;
    // SAFETY: info is writable for the full ABI size requested by this flavor.
    let read = unsafe {
        proc_pidinfo(
            std::process::id() as i32,
            PROC_PIDTASKINFO,
            0,
            std::ptr::from_mut(&mut info).cast(),
            size,
        )
    };
    assert_eq!(
        read,
        size,
        "proc_pidinfo: {}",
        std::io::Error::last_os_error()
    );
    assert!(info.thread_count > 0, "invalid native thread count");
    info.thread_count
}
