use crate::constants::{assemble, explicit};
use ferreth_compiler::{
    compiler::compile_evm_bytecode,
    rv64::{
        executor::{IntegerRegister, Rv64Executor, RvemuExecutor},
        guest::{initialize_guest_state, read_guest_result},
        memory::{ENTRY_PC, EXIT_PC, validate_generated_code},
    },
};
use std::fmt::Write;

const REPEATED: &[u8] = &[0x60, 0];
const MIXED: &[u8] = &[0x60, 0, 0x80, 0x60, 1, 0x01, 0x03, 0x5a, 0x50, 0x50];
const DENSE: [u64; 4] = [
    0x0123_4567_89ab_cdef,
    0xaaaa_aaaa_aaaa_aaaa,
    0x5555_5555_5555_5555,
    0xffff_ffff_ffff_ffff,
];

fn source(pattern: &[u8], cycles: usize, stop: bool, fixed: bool, limbs: [u64; 4]) -> String {
    // Legally compile an unchanged PUSH1 placeholder for each candidate
    // site. Use the real production sources for the surrounding fragments,
    // publishers, local guard and continuation. Replace only the push stores.
    let mut bytecode = pattern.repeat(cycles);
    if stop {
        bytecode.push(0);
    }
    let template = compile_evm_bytecode(&bytecode).unwrap();
    let mut replacement = String::new();
    for (index, limb) in limbs.into_iter().enumerate() {
        for instruction in explicit(limb, fixed) {
            writeln!(replacement, "    {instruction}").unwrap();
        }
        writeln!(replacement, "    sd t0, {}(s1)", index * 8).unwrap();
    }
    let old = "    addi t0, zero, 0\n    sd t0, 0(s1)\n    sd zero, 8(s1)\n    sd zero, 16(s1)\n    sd zero, 24(s1)\n";
    assert_eq!(template.assembly().matches(old).count(), cycles);
    template.assembly().replace(old, &replacement)
}

fn transfer_ranges(bytes: &[u8]) -> [(i32, i32); 2] {
    let mut ranges = [(i32::MAX, i32::MIN); 2];
    for (index, chunk) in bytes.chunks_exact(4).enumerate() {
        let word = u32::from_le_bytes(chunk.try_into().unwrap());
        assert_eq!(word & 3, 3);
        let sign = (word as i32) >> 31;
        let (kind, delta) = match word & 127 {
            0x63 => (
                0,
                (sign << 12)
                    | (((word >> 7 & 1) << 11 | (word >> 25 & 63) << 5 | (word >> 8 & 15) << 1)
                        as i32),
            ),
            0x6f => (
                1,
                (sign << 20)
                    | (((word >> 12 & 255) << 12
                        | (word >> 20 & 1) << 11
                        | (word >> 21 & 1023) << 1) as i32),
            ),
            _ => continue,
        };
        let target = (4 * index) as i32 + delta;
        assert_eq!(target % 4, 0);
        assert!((0..bytes.len() as i32).contains(&target));
        let (min, max) = &mut ranges[kind];
        *min = (*min).min(delta);
        *max = (*max).max(delta);
    }
    ranges
}

fn execute(
    image: &asm_rs::AssemblyResult,
    publishers: &[u64],
    gas: u64,
    label: &str,
    limbs: [u64; 4],
) {
    let mut executor = RvemuExecutor::new().unwrap();
    executor.load_code(image.bytes()).unwrap();
    executor
        .write_memory(EXIT_PC, &0x0010_0073u32.to_le_bytes())
        .unwrap();
    initialize_guest_state(&mut executor, gas).unwrap();
    let steps = (image.len() / 4) as u64;
    let body = executor.execute_until(ENTRY_PC, publishers, steps).unwrap();
    let mut live = [0; 8];
    executor.read_memory(0x8010_0020, &mut live).unwrap();
    let live = u64::from_le_bytes(live);
    let publisher = executor
        .execute(body.exit_pc, EXIT_PC, steps - body.executed_instructions)
        .unwrap();
    let result = read_guest_result(&mut executor, &publisher, gas).unwrap();
    assert_eq!(
        executor.read_register(IntegerRegister::EVM_STACK_NEXT_FREE),
        result.final_s1()
    );
    println!(
        "exec\t{label}\tgas={gas}\tstatus={:?}\tcode={}\tdepth={}\tprepublisher_live={live}\tremaining={}\tbody={}\tpublisher={}\ttotal={}",
        result.status(),
        result.exception_code(),
        result.stack_depth(),
        result.remaining_gas(),
        body.executed_instructions,
        publisher.executed_instructions,
        body.executed_instructions + publisher.executed_instructions
    );
    assert_eq!(live, if label == "funded-overflow" { 4 } else { 0 });
    if label == "funded-overflow" {
        assert!(result.stack().iter().all(|word| word.as_limbs() == &limbs));
    }
    match label {
        "early-oog" => assert_eq!(
            (
                result.exception_code(),
                result.stack_depth(),
                result.remaining_gas()
            ),
            (3, 0, 0)
        ),
        "funded-overflow" => assert_eq!(
            (
                result.exception_code(),
                result.stack_depth(),
                result.remaining_gas()
            ),
            (1, 1024, 0)
        ),
        "balanced" => assert_eq!(
            (
                result.exception_code(),
                result.stack_depth(),
                result.remaining_gas()
            ),
            (0, 0, 0)
        ),
        _ => unreachable!(),
    }
}

pub fn run() {
    let mut cases = Vec::new();
    for (pattern, name) in [(REPEATED, "repeated"), (MIXED, "mixed")] {
        for stop in [false, true] {
            cases.push((pattern, name, stop, true, DENSE));
            // Matched dense case and a deliberately sparse extreme.
            cases.push((pattern, name, stop, false, DENSE));
            // The sparse mixed candidate fits inside the supported template capacity.
            cases.push((pattern, name, stop, false, [0; 4]));
        }
    }
    for (pattern, name, stop, fixed, limbs) in cases {
        let single = assemble(&source(pattern, 1, stop, fixed, limbs)).unwrap();
        let normal = single.label_address("normal_exit").unwrap();
        let tail = single.len() - (normal - ENTRY_PC) as usize;
        let cycle_bytes = (normal - ENTRY_PC) as usize - usize::from(stop) * 4;
        let max = ((EXIT_PC - ENTRY_PC) as usize - tail - usize::from(stop) * 4) / cycle_bytes;
        let strategy = if fixed {
            "fixed-dense"
        } else if limbs == DENSE {
            "variable-dense"
        } else {
            "variable-zero"
        };
        println!(
            "{name}\t{strategy}\tstop={stop}\tcycle_bytes={cycle_bytes}\tpublisher_bytes={tail}\tpredicted_last={max}"
        );
        for count in [max, max + 1] {
            let source = source(pattern, count, stop, fixed, limbs);
            let labels = source.lines().filter(|line| line.ends_with(':')).count();
            match assemble(&source) {
                Ok(image) => {
                    let fit = validate_generated_code(ENTRY_PC, image.len());
                    assert_eq!(fit.is_ok(), count == max);
                    let publishers: Vec<_> = [
                        "normal_exit",
                        "binary_stack_underflow_exit",
                        "push1_stack_overflow_exit",
                        "out_of_gas_exit",
                    ]
                    .iter()
                    .filter_map(|label| image.label_address(label))
                    .collect();
                    let oog_delta = publishers.last().unwrap() - (ENTRY_PC + 20);
                    let [branch, jal] = transfer_ranges(image.bytes());
                    println!(
                        "image\tcycles={count}\tbytes={}\tlabels={labels}\tfirst_oog_delta={oog_delta}\tbranch={branch:?}\tjal={jal:?}\tlayout={fit:?}",
                        image.len()
                    );
                    if count == max {
                        execute(&image, &publishers, 0, "early-oog", limbs);
                        if pattern == REPEATED {
                            execute(&image, &publishers, 3 * 1025 + 4, "funded-overflow", limbs);
                        } else {
                            execute(&image, &publishers, 21 * count as u64, "balanced", limbs);
                        }
                    }
                }
                Err(error) => {
                    assert_eq!(count, max + 1);
                    println!("image\tcycles={count}\tlabels={labels}\tassembly_error={error:?}");
                }
            }
        }
    }
}
