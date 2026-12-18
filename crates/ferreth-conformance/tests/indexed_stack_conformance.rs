use ferreth_compiler::{
    compiler::compile_evm_bytecode,
    orchestrator::{
        OrchestratorError, OrchestratorResult, execute_guest_evm_bytecode_with_initial_stack,
    },
    rv64::{guest::GuestExecutionStatus, memory::EVM_STACK_REGION},
};
use revm::{
    interpreter::{InstructionResult, interpreter_types::Jumps},
    primitives::U256,
};

#[path = "support/revm_frame.rs"]
mod revm_frame;

fn seed(depth: usize) -> Vec<U256> {
    (1..=depth as u64)
        .map(|slot| {
            U256::from_limbs([
                0x0123_4567_89ab_0000 | slot,
                0xfedc_ba98_7654_0000 | slot,
                0x8000_0000_0000_0000 | slot,
                0xab00_7f80_605a_0000 | slot,
            ])
        })
        .collect()
}

fn depths(n: usize, swap: bool) -> Vec<usize> {
    let mut depths = vec![0, n - 1, n, n + 1, 1023, 1024];
    if swap {
        depths.push(n + 2);
    }
    depths.sort_unstable();
    depths.dedup();
    depths
}

// Independent Cancun stack oracle for both indexed families.
fn expected(opcode: u8, initial: &[U256], gas: u64) -> (u64, Vec<U256>) {
    let mut stack = initial.to_vec();
    let depth = stack.len();
    if gas < 3 {
        return (3, stack);
    }
    if opcode < 0x90 {
        let n = usize::from(opcode - 0x7f);
        if depth < n {
            return (2, stack);
        }
        if depth == 1024 {
            return (1, stack);
        }
        stack.push(stack[depth - n]);
    } else {
        let n = usize::from(opcode - 0x8f);
        if depth <= n {
            return (2, stack);
        }
        stack.swap(depth - 1, depth - 1 - n);
    }
    (0, stack)
}

#[test]
fn indexed_stack_reference_matrix() {
    let mut rows = 0;
    for opcode in 0x80..=0x9f {
        let swap = opcode >= 0x90;
        let n = usize::from(if swap { opcode - 0x8f } else { opcode - 0x7f });
        for depth in depths(n, swap) {
            let initial = seed(depth);
            for gas in [0, 1, 2, 3, 4, u64::MAX] {
                let id = format!("opcode={opcode:02x} depth={depth} gas={gas}");
                let (exception, stack) = expected(opcode, &initial, gas);
                let (interpreter, raw) =
                    revm_frame::run_cancun_frame(&id, &[opcode, 0], &initial, gas).unwrap();
                let reason = match exception {
                    0 => InstructionResult::Stop,
                    1 => InstructionResult::StackOverflow,
                    2 if swap => InstructionResult::StackUnderflow,
                    2 => InstructionResult::StackOverflow,
                    3 => InstructionResult::OutOfGas,
                    _ => unreachable!(),
                };
                assert_eq!(raw.result, reason, "{id}");
                assert_eq!(interpreter.stack.data(), &stack, "{id} raw stack");
                let settled = if exception == 0 {
                    raw.gas.remaining()
                } else {
                    0
                };
                assert_eq!(settled, if exception == 0 { gas - 3 } else { 0 }, "{id}");
                // The complete raw stack is reproducible from the seed and asserted
                // transformation above. Record its relation to that input compactly.
                println!(
                    "{id} raw={:?} pc={} raw_remaining={} settled={} stack={} len={} guest_code={exception}",
                    raw.result,
                    interpreter.bytecode.pc(),
                    raw.gas.remaining(),
                    settled,
                    if exception != 0 {
                        "seed"
                    } else if swap {
                        "swapped"
                    } else {
                        "appended"
                    },
                    stack.len()
                );
                rows += 1;
            }
        }
    }
    println!("reference rows={rows}");
}

#[test]
fn dup_family_admits_every_index() {
    let mut failures = Vec::new();
    for opcode in 0x80..=0x8f {
        if let Err(error) = compile_evm_bytecode(&[0x60, 0x8f, opcode, 0x00]) {
            failures.push(format!("DUP opcode {opcode:02x}: {error}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(compile_evm_bytecode(&[0xa0]).is_err());
}

fn check_dup_frame(
    code: &[u8],
    initial: &[U256],
    gas: u64,
    exception: u64,
    remaining: u64,
    stack: &[U256],
) {
    let reason = match exception {
        0 => InstructionResult::Stop,
        1 | 2 => InstructionResult::StackOverflow,
        3 => InstructionResult::OutOfGas,
        _ => unreachable!(),
    };
    check_indexed_frame(code, initial, gas, exception, remaining, stack, reason);
}

fn check_indexed_frame(
    code: &[u8],
    initial: &[U256],
    gas: u64,
    exception: u64,
    remaining: u64,
    stack: &[U256],
    reason: InstructionResult,
) -> OrchestratorResult {
    let id = format!("code={code:02x?} depth={} gas={gas}", initial.len());
    let (interpreter, raw) = revm_frame::run_cancun_frame(&id, code, initial, gas).unwrap();
    assert_eq!(raw.result, reason, "{id}");
    println!(
        "{id} raw={:?} pc={} raw_remaining={} raw_depth={} settled={remaining}",
        raw.result,
        interpreter.bytecode.pc(),
        raw.gas.remaining(),
        interpreter.stack.data().len()
    );
    if exception == 0 {
        assert_eq!(interpreter.stack.data(), stack, "{id}");
        assert_eq!(raw.gas.remaining(), remaining, "{id}");
    } else {
        assert_eq!(remaining, 0);
    }
    let result = execute_guest_evm_bytecode_with_initial_stack(code, initial, gas)
        .unwrap_or_else(|error| panic!("{id}: {error:?}"));
    let guest = result.guest_result();
    assert_eq!(
        guest.status(),
        if exception == 0 {
            GuestExecutionStatus::Normal
        } else {
            GuestExecutionStatus::GuestException
        },
        "{id}"
    );
    assert_eq!(guest.exception_code(), exception, "{id}");
    assert_eq!(
        (guest.gas_limit(), guest.remaining_gas(), guest.gas_used()),
        (gas, remaining, gas - remaining),
        "{id}"
    );
    assert_eq!(guest.stack(), stack, "{id}");
    assert_eq!(
        guest.final_s1(),
        EVM_STACK_REGION.start() + 32 * stack.len() as u64,
        "{id}"
    );
    assert!(result.instruction_metrics().total() <= result.machine_code().len() as u64 / 4);
    result
}

#[test]
fn dup_family_boundary_matrix() {
    for opcode in 0x80..=0x8f {
        let n = usize::from(opcode - 0x7f);
        for depth in depths(n, false) {
            let initial = seed(depth);
            for gas in [0, 1, 2, 3, 4, u64::MAX] {
                let (code, stack) = expected(opcode, &initial, gas);
                check_dup_frame(
                    &[opcode, 0],
                    &initial,
                    gas,
                    code,
                    if code == 0 { gas - 3 } else { 0 },
                    &stack,
                );
            }
        }
    }
    assert!(matches!(
        execute_guest_evm_bytecode_with_initial_stack(&[0x8f], &seed(1025), 3),
        Err(OrchestratorError::InitialStackTooDeep { depth: 1025 })
    ));
}

#[test]
fn dup_family_mixed_successors() {
    for opcode in 0x80..=0x8f {
        let n = usize::from(opcode - 0x7f);
        let mut initial = seed(n + 1);
        initial[0] = U256::MAX;
        initial[1] = U256::ZERO;
        let mut stack = initial[..n].to_vec();
        stack.push(stack[0]);
        stack.push(U256::from(2));
        check_dup_frame(&[0x50, opcode, 0x5a], &initial, 9, 0, 2, &stack);
    }
    let initial = seed(1022);
    let mut full = initial.clone();
    full.extend([initial[1006], initial[1007]]);
    check_dup_frame(&[0x8f, 0x8f, 0x8f], &initial, 9, 1, 0, &full);

    let initial = seed(16);
    let mut stack = initial.clone();
    let code: Vec<_> = (0x80..=0x8f).collect();
    for n in 1..=16 {
        stack.push(stack[stack.len() - n]);
    }
    check_dup_frame(&code, &initial, 48, 0, 0, &stack);
}

#[test]
fn swap_family_admits_every_index() {
    let mut failures = Vec::new();
    for opcode in 0x90..=0x9f {
        if let Err(error) = compile_evm_bytecode(&[0x60, 0x9f, opcode, 0x00]) {
            failures.push(format!("SWAP opcode {opcode:02x}: {error}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn swap_family_boundary_matrix() {
    let mut rows = 0;
    for opcode in 0x90..=0x9f {
        let n = usize::from(opcode - 0x8f);
        for depth in depths(n, true) {
            let initial = seed(depth);
            for gas in [0, 1, 2, 3, 4, u64::MAX] {
                let (code, stack) = expected(opcode, &initial, gas);
                let reason = match code {
                    0 => InstructionResult::Stop,
                    2 => InstructionResult::StackUnderflow,
                    3 => InstructionResult::OutOfGas,
                    _ => unreachable!(),
                };
                check_indexed_frame(
                    &[opcode, 0],
                    &initial,
                    gas,
                    code,
                    if code == 0 { gas - 3 } else { 0 },
                    &stack,
                    reason,
                );
                rows += 1;
            }
        }
    }
    assert_eq!(rows, 666);
    assert!(matches!(
        execute_guest_evm_bytecode_with_initial_stack(&[0x9f], &seed(1025), 3),
        Err(OrchestratorError::InitialStackTooDeep { depth: 1025 })
    ));
}

#[test]
fn swap_family_identity_and_successors() {
    for opcode in 0x90..=0x9f {
        let n = usize::from(opcode - 0x8f);
        let mut initial = seed(n + 1);
        check_indexed_frame(
            &[opcode, opcode],
            &initial,
            6,
            0,
            0,
            &initial,
            InstructionResult::Stop,
        );
        initial[0] = U256::MAX;
        initial[n] = U256::ZERO;
        let mut stack = initial.clone();
        stack.swap(0, n);
        stack.push(U256::from(u64::MAX - 5));
        check_indexed_frame(
            &[opcode, 0x5a, 0],
            &initial,
            u64::MAX,
            0,
            u64::MAX - 5,
            &stack,
            InstructionResult::Stop,
        );
        initial[n] = U256::MAX;
        check_indexed_frame(
            &[opcode],
            &initial,
            3,
            0,
            0,
            &initial,
            InstructionResult::Stop,
        );
    }
}

#[test]
fn combined_indexed_stack_all_encodings() {
    let code: Vec<_> = (1..=16).flat_map(|n| [0x7f + n, 0x8f + n]).collect();
    for (depth, gas, stop, exception, body, publisher) in [
        (17, 96, true, 0, 768, 9),
        (1008, 96, false, 0, 767, 9),
        (1008, 95, false, 3, 747, 10),
        (1009, 96, false, 1, 732, 10),
    ] {
        let initial = seed(depth);
        let mut stack = initial.clone();
        let mut remaining = gas;
        let mut expected_exception = 0;
        for &opcode in &code {
            let (fault, next) = expected(opcode, &stack, remaining);
            if fault != 0 {
                expected_exception = fault;
                remaining = 0;
                break;
            }
            stack = next;
            remaining -= 3;
        }
        assert_eq!(expected_exception, exception);
        let mut bytecode = code.clone();
        bytecode.extend(stop.then_some(0));
        let program = compile_evm_bytecode(&bytecode).unwrap();
        assert_eq!(program.instruction_limit(), 886 + u64::from(stop));
        let reason = match exception {
            0 => InstructionResult::Stop,
            1 => InstructionResult::StackOverflow,
            3 => InstructionResult::OutOfGas,
            _ => unreachable!(),
        };
        let observed = check_indexed_frame(
            &bytecode, &initial, gas, exception, remaining, &stack, reason,
        );
        assert_eq!(observed.machine_code(), program.machine_code());
        assert_eq!(observed.instruction_metrics().opcode_body(), body);
        assert_eq!(
            observed.instruction_metrics().guest_termination(),
            publisher
        );
        println!(
            "all32 depth={depth} gas={gas} stop={stop} exception={exception} final_depth={} body={body} publisher={publisher} limit={}",
            stack.len(),
            program.instruction_limit()
        );
    }
}

#[test]
fn combined_indexed_stack_pop_and_gas_successors() {
    let initial = seed(17);
    let mut expected_stack = initial.clone();
    expected_stack.swap(0, 16);
    expected_stack.push(U256::from(u64::MAX - 10));
    let observed = check_indexed_frame(
        &[0x9f, 0x8f, 0x50, 0x5a, 0],
        &initial,
        u64::MAX,
        0,
        u64::MAX - 10,
        &expected_stack,
        InstructionResult::Stop,
    );
    assert_eq!(observed.instruction_metrics().opcode_body(), 76);
    assert_eq!(observed.instruction_metrics().guest_termination(), 9);
}
