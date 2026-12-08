//! Standalone Phase 0 probe using Ferreth's public APIs.

use ferreth_compiler::{
    compiler::{compile_evm_bytecode, CompiledRv64Program},
    orchestrator::{execute_guest_evm_bytecode, OrchestratorError},
};

const ROTATION: [u8; 7] = [0x60, 0x7f, 0x80, 0x01, 0x5a, 0x03, 0x50];

fn input(pattern: &[u8], count: usize, stop: bool) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (index, &opcode) in pattern.iter().cycle().take(count).enumerate() {
        bytes.push(opcode);
        match opcode {
            0x60 => bytes.push(index as u8),
            0x7f => bytes.extend((0..32).map(|j| (31 * index + 7 * j) as u8)),
            _ => {}
        }
    }
    bytes.extend(stop.then_some(0));
    bytes
}

fn jal_displacement(word: u32) -> i32 {
    let immediate = ((word >> 31) << 20)
        | (((word >> 12) & 0xff) << 12)
        | (((word >> 20) & 1) << 11)
        | (((word >> 21) & 0x3ff) << 1);
    ((immediate << 11) as i32) >> 11
}

fn print_image(program: &CompiledRv64Program, expected_size: usize) {
    let bytes = program.machine_code();
    assert_eq!(bytes.len(), expected_size);
    assert!(program.entry_pc() + bytes.len() as u64 <= program.exit_pc());
    let mut words = bytes.chunks_exact(4).map(|chunk| {
        let word = u32::from_le_bytes(chunk.try_into().unwrap());
        assert_eq!(word & 3, 3, "expected base 32-bit instruction");
        word
    });
    let first_oog_word = words.clone().nth(5).unwrap();
    assert_eq!(first_oog_word & 0x7f, 0x6f);
    let first_oog = jal_displacement(first_oog_word);
    let max_jal = words
        .by_ref()
        .filter(|word| word & 0x7f == 0x6f)
        .map(jal_displacement)
        .max()
        .unwrap();
    assert_eq!(
        (program.entry_pc() + 20).checked_add_signed(i64::from(first_oog)),
        program.termination_entry_pcs().last().copied()
    );
    let labels = program
        .assembly()
        .lines()
        .filter(|line| line.ends_with(':'))
        .count();
    let fingerprint = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    println!(
        "  OK image_bytes={} labels={labels} code_end={:#x} first_oog=+{first_oog} max_jal=+{max_jal} fnv1a64={fingerprint:016x}",
        bytes.len(),
        program.entry_pc() + bytes.len() as u64
    );
}

fn main() {
    for (name, pattern, stop, last, size) in [
        ("PUSH1", &[0x60][..], false, 13_795, 1_048_536),
        ("PUSH32", &[0x7f][..], false, 4_227, 1_048_412),
        ("ADD", &[0x01][..], false, 5_139, 1_048_472),
        ("SUB", &[0x03][..], false, 5_139, 1_048_472),
        ("DUP1", &[0x80][..], false, 10_921, 1_048_572),
        ("POP", &[0x50][..], false, 21_842, 1_048_532),
        ("GAS", &[0x5a][..], false, 13_795, 1_048_536),
        ("mixed", &ROTATION[..], false, 7_708, 1_048_384),
        ("DUP1", &[0x80][..], true, 10_920, 1_048_480),
    ] {
        for (count, accepted) in [(last, true), (last + 1, false)] {
            let bytecode = input(pattern, count, stop);
            println!(
                "{name} count={count} stop={stop} input_bytes={}",
                bytecode.len()
            );
            let compilation = compile_evm_bytecode(&bytecode);
            if accepted {
                print_image(&compilation.unwrap(), size);
            } else {
                let error = compilation.unwrap_err();
                println!("  compiler debug={error:?}\n  compiler display={error}");
                let Err(host_error) = execute_guest_evm_bytecode(&bytecode, 0) else {
                    panic!("oversized input reached execution");
                };
                println!("  host display={host_error}");
                assert_eq!(host_error, OrchestratorError::Compile(error));
            }
        }
    }
}
