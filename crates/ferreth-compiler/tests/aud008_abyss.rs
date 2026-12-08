use std::{
    env,
    process::{Command, Output},
};

use ferreth_compiler::{
    orchestrator::execute_guest_evm_bytecode,
    rv64::executor::{IntegerRegister, Rv64Executor, RvemuExecutor},
};

const ENTRY_PC: u64 = RvemuExecutor::DRAM_BASE;
const EXIT_PC: u64 = 0x800f_fffc;

const ADDI_X5_X0_42: u32 = 0x02a0_0293;
const LBU_X6_0_X5: u32 = 0x0002_c303;
const LD_X6_0_X5: u32 = 0x0002_b303;
const SD_X6_0_X5: u32 = 0x0062_b023;
const SB_X6_0_X5: u32 = 0x0062_8023;
const C_NOPS: u32 = 0x0001_0001;
const FENCE: u32 = 0x0000_000f;
const CSRR_S_X6_MSTATUS_X0: u32 = 0x3000_2373;
const RESERVED_SLLI_X6_X0_0: u32 = 0x0400_1313;
const EBREAK: u32 = 0x0010_0073;
const JAL_X0_SELF: u32 = 0x0000_006f;

#[derive(Clone, Copy)]
struct Specimen {
    name: &'static str,
    expected_child_exit: i32,
    expected_behavior: &'static str,
    panic_marker: Option<&'static str>,
}

const SPECIMENS: &[Specimen] = &[
    Specimen {
        name: "canonical_verified_image",
        expected_child_exit: 0,
        expected_behavior: "normal publication with stack [42] and gas used 3",
        panic_marker: None,
    },
    Specimen {
        name: "raw_positive_control",
        expected_child_exit: 0,
        expected_behavior: "ExecutionReport reaches EXIT_PC with x5=42",
        panic_marker: None,
    },
    Specimen {
        name: "load_last_byte",
        expected_child_exit: 0,
        expected_behavior: "LBU at DRAM_END - 1 reads 0xa5",
        panic_marker: None,
    },
    Specimen {
        name: "store_last_byte",
        expected_child_exit: 0,
        expected_behavior: "SB at DRAM_END - 1 writes 0x5a",
        panic_marker: None,
    },
    Specimen {
        name: "load_last_doubleword",
        expected_child_exit: 0,
        expected_behavior: "LD at DRAM_END - 8 reads 0x1817161514131211",
        panic_marker: None,
    },
    Specimen {
        name: "misaligned_load",
        expected_child_exit: 0,
        expected_behavior: "EEI may trap or complete the misaligned LD",
        panic_marker: None,
    },
    Specimen {
        name: "load_outside_region",
        expected_child_exit: 0,
        expected_behavior: "LD outside DRAM returns LoadAccessFault, not a panic",
        panic_marker: None,
    },
    Specimen {
        name: "store_outside_region",
        expected_child_exit: 0,
        expected_behavior: "SD outside DRAM returns StoreAMOAccessFault, not a panic",
        panic_marker: None,
    },
    Specimen {
        name: "load_at_exclusive_end",
        expected_child_exit: 101,
        expected_behavior: "LBU at DRAM_END returns LoadAccessFault without host panic",
        panic_marker: Some(
            "index out of bounds: the len is 1073741824 but the index is 1073741824",
        ),
    },
    Specimen {
        name: "load_crossing_end",
        expected_child_exit: 101,
        expected_behavior: "LD crossing DRAM_END returns LoadAccessFault without host panic",
        panic_marker: Some(
            "index out of bounds: the len is 1073741824 but the index is 1073741824",
        ),
    },
    Specimen {
        name: "store_at_exclusive_end",
        expected_child_exit: 101,
        expected_behavior: "SB at DRAM_END returns StoreAMOAccessFault without host panic",
        panic_marker: Some(
            "index out of bounds: the len is 1073741824 but the index is 1073741824",
        ),
    },
    Specimen {
        name: "store_crossing_end",
        expected_child_exit: 101,
        expected_behavior: "SD crossing DRAM_END returns StoreAMOAccessFault without host panic",
        panic_marker: Some(
            "index out of bounds: the len is 1073741824 but the index is 1073741824",
        ),
    },
    Specimen {
        name: "fetch_at_exclusive_end",
        expected_child_exit: 101,
        expected_behavior: "fetch at DRAM_END returns InstructionAccessFault without host panic",
        panic_marker: Some(
            "index out of bounds: the len is 1073741824 but the index is 1073741824",
        ),
    },
    Specimen {
        name: "reserved_slli_funct6",
        expected_child_exit: 0,
        expected_behavior: "reserved SLLI funct6 raises IllegalInstruction",
        panic_marker: None,
    },
    Specimen {
        name: "architectural_breakpoint",
        expected_child_exit: 0,
        expected_behavior: "EBREAK returns ExecutionFault containing Breakpoint",
        panic_marker: None,
    },
    Specimen {
        name: "compressed_and_two_mod_four_target",
        expected_child_exit: 0,
        expected_behavior: "RV64C JAL to a 2-mod-4 C.NOP reaches EXIT_PC",
        panic_marker: None,
    },
    Specimen {
        name: "fence",
        expected_child_exit: 0,
        expected_behavior: "valid FENCE executes in the sequential test",
        panic_marker: None,
    },
    Specimen {
        name: "csr",
        expected_child_exit: 0,
        expected_behavior: "valid M-mode CSRRS completes",
        panic_marker: None,
    },
    Specimen {
        name: "instruction_limit",
        expected_child_exit: 0,
        expected_behavior: "self-loop returns InstructionLimitExceeded at 3",
        panic_marker: None,
    },
];

fn program(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

fn jal_x0(from_pc: u64, target_pc: u64) -> u32 {
    let offset =
        i32::try_from(target_pc as i64 - from_pc as i64).expect("test jump offset fits i32");
    assert_eq!(offset & 1, 0, "JAL target must be two-byte aligned");
    assert!(
        (-(1 << 20)..(1 << 20)).contains(&offset),
        "test jump offset fits JAL"
    );
    let immediate = offset as u32 & 0x001f_ffff;
    ((immediate & 0x0000_07fe) << 20)
        | ((immediate & 0x0000_0800) << 9)
        | (immediate & 0x000f_f000)
        | ((immediate & 0x0010_0000) << 11)
        | 0x6f
}

fn run_raw(
    name: &str,
    image: &[u32],
    entry_pc: u64,
    registers: &[(u8, u64)],
    initial_memory: &[(u64, &[u8])],
    instruction_limit: u64,
) {
    let mut executor = RvemuExecutor::new().expect("construct headless executor");
    let bytes = program(image);
    executor.load_code(&bytes).expect("load raw RV64 image");
    for (index, value) in registers {
        executor.write_register(
            IntegerRegister::new(*index).expect("valid register index"),
            *value,
        );
    }
    for (address, value) in initial_memory {
        executor
            .write_memory(*address, value)
            .expect("initialize specimen data");
    }

    println!(
        "case={name} image_le={bytes:02x?} entry_pc={entry_pc:#018x} exit_pc={EXIT_PC:#018x} \
         instruction_limit={instruction_limit} registers={registers:?} initial_memory={initial_memory:?}"
    );
    let result = executor.execute(entry_pc, EXIT_PC, instruction_limit);
    println!("result={result:?}");
    for index in [5, 6] {
        let register = IntegerRegister::new(index).expect("valid register index");
        println!("x{index}={:#018x}", executor.read_register(register));
    }
    if name == "store_last_byte" {
        let mut final_byte = [0];
        executor
            .read_memory(RvemuExecutor::DRAM_END - 1, &mut final_byte)
            .expect("read back final DRAM byte");
        println!("final_dram_byte={:#04x}", final_byte[0]);
    }
}

fn run_specimen(name: &str) {
    let data = [0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18];
    let tail_jump = jal_x0(ENTRY_PC + 4, EXIT_PC);
    let end = RvemuExecutor::DRAM_END;

    match name {
        "canonical_verified_image" => {
            let result = execute_guest_evm_bytecode(&[0x60, 0x2a, 0x00], 3)
                .expect("execute compiler-verified EVM image");
            let image = result
                .machine_code()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            println!(
                "case={name} evm_bytecode=602a00 initial_stack=[] gas_limit=3 \
                 entry_pc={ENTRY_PC:#018x} exit_pc={EXIT_PC:#018x} \
                 image_le_hex={image} guest_result={:?} instruction_metrics={:?}",
                result.guest_result(),
                result.instruction_metrics()
            );
        }
        "raw_positive_control" => {
            run_raw(name, &[ADDI_X5_X0_42, tail_jump], ENTRY_PC, &[], &[], 4);
        }
        "load_last_byte" => {
            let address = end - 1;
            run_raw(
                name,
                &[LBU_X6_0_X5, tail_jump],
                ENTRY_PC,
                &[(5, address)],
                &[(address, &[0xa5])],
                4,
            );
        }
        "store_last_byte" => {
            let address = end - 1;
            run_raw(
                name,
                &[SB_X6_0_X5, tail_jump],
                ENTRY_PC,
                &[(5, address), (6, 0x5a)],
                &[],
                4,
            );
        }
        "load_last_doubleword" => {
            let address = end - 8;
            run_raw(
                name,
                &[LD_X6_0_X5, tail_jump],
                ENTRY_PC,
                &[(5, address)],
                &[(address, &data)],
                4,
            );
        }
        "misaligned_load" => {
            let address = ENTRY_PC + 0x2001;
            run_raw(
                name,
                &[LD_X6_0_X5, tail_jump],
                ENTRY_PC,
                &[(5, address)],
                &[(address, &data)],
                4,
            );
        }
        "load_outside_region" => {
            run_raw(
                name,
                &[LD_X6_0_X5, tail_jump],
                ENTRY_PC,
                &[(5, end + 8)],
                &[],
                4,
            );
        }
        "store_outside_region" => {
            run_raw(
                name,
                &[SD_X6_0_X5, tail_jump],
                ENTRY_PC,
                &[(5, end + 8), (6, 0x1817_1615_1413_1211)],
                &[],
                4,
            );
        }
        "load_at_exclusive_end" => {
            run_raw(
                name,
                &[LBU_X6_0_X5, tail_jump],
                ENTRY_PC,
                &[(5, end)],
                &[],
                4,
            );
        }
        "load_crossing_end" => {
            run_raw(
                name,
                &[LD_X6_0_X5, tail_jump],
                ENTRY_PC,
                &[(5, end - 4)],
                &[],
                4,
            );
        }
        "store_at_exclusive_end" => {
            run_raw(
                name,
                &[SB_X6_0_X5, tail_jump],
                ENTRY_PC,
                &[(5, end), (6, 0xa5)],
                &[],
                4,
            );
        }
        "store_crossing_end" => {
            run_raw(
                name,
                &[SD_X6_0_X5, tail_jump],
                ENTRY_PC,
                &[(5, end - 4), (6, 0x1817_1615_1413_1211)],
                &[],
                4,
            );
        }
        "fetch_at_exclusive_end" => {
            let entry_pc = end - 4;
            let image = [jal_x0(entry_pc, end)];
            let mut executor = RvemuExecutor::new().expect("construct headless executor");
            executor.load_code(&[]).expect("load empty image");
            executor
                .write_memory(entry_pc, &program(&image))
                .expect("place final in-range instruction");
            println!(
                "case={name} image_le={:02x?} entry_pc={entry_pc:#018x} \
                 exit_pc={EXIT_PC:#018x} instruction_limit=2",
                program(&image)
            );
            println!("result={:?}", executor.execute(entry_pc, EXIT_PC, 2));
        }
        "reserved_slli_funct6" => {
            run_raw(
                name,
                &[RESERVED_SLLI_X6_X0_0, tail_jump],
                ENTRY_PC,
                &[],
                &[],
                4,
            );
        }
        "architectural_breakpoint" => {
            run_raw(name, &[EBREAK, tail_jump], ENTRY_PC, &[], &[], 4);
        }
        "compressed_and_two_mod_four_target" => {
            let image = [
                jal_x0(ENTRY_PC, ENTRY_PC + 6),
                C_NOPS,
                jal_x0(ENTRY_PC + 8, EXIT_PC),
            ];
            run_raw(name, &image, ENTRY_PC, &[], &[], 4);
        }
        "fence" => {
            run_raw(name, &[FENCE, tail_jump], ENTRY_PC, &[], &[], 4);
        }
        "csr" => {
            run_raw(
                name,
                &[CSRR_S_X6_MSTATUS_X0, tail_jump],
                ENTRY_PC,
                &[],
                &[],
                4,
            );
        }
        "instruction_limit" => {
            run_raw(name, &[JAL_X0_SELF], ENTRY_PC, &[], &[], 3);
        }
        _ => panic!("unknown AUD-008 specimen {name}"),
    }
}

#[test]
#[ignore = "AUD-008 subprocess specimen; invoked by run_laboratory"]
fn specimen_child() {
    let name = env::var("AUD008_CASE").expect("AUD008_CASE selects one specimen");
    run_specimen(&name);
}

fn display_child_output(specimen: Specimen, output: Output) {
    println!(
        "\n=== {} | expected behavior: {} | baseline child exit expected: {} | observed child exit {:?} ===",
        specimen.name,
        specimen.expected_behavior,
        specimen.expected_child_exit,
        output.status.code()
    );
    print!("{}", String::from_utf8_lossy(&output.stdout));
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        output.status.code(),
        Some(specimen.expected_child_exit),
        "unexpected outcome for specimen {}",
        specimen.name
    );
    if let Some(marker) = specimen.panic_marker {
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(marker),
            "specimen {} exited by panic without expected bounds diagnostic",
            specimen.name
        );
    }
}

#[test]
#[ignore = "bounded AUD-008 research reproduction; isolates every specimen"]
fn run_laboratory() {
    let executable = env::current_exe().expect("locate integration-test executable");
    for specimen in SPECIMENS {
        let output = Command::new(&executable)
            .args([
                "--exact",
                "specimen_child",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("AUD008_CASE", specimen.name)
            .output()
            .expect("launch isolated specimen process");
        display_child_output(*specimen, output);
    }
}
