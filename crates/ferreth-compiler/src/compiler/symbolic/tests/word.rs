use super::*;
use crate::orchestrator::{
    execute_guest_evm_bytecode, execute_guest_evm_bytecode_with_initial_stack,
};

const OPS: [u8; 8] = [0x10, 0x11, 0x12, 0x14, 0x15, 0x16, 0x17, 0x19];
const WORDS: [u64; 8] = [32, 32, 32, 35, 25, 29, 29, 23];

#[test]
fn comparison_bitwise_stepped_faults_preserve_allocation_and_live_gas() {
    let seed = [U256::from_limbs([1, 2, 3, 4]), U256::MAX];
    for (opcode, words) in OPS.into_iter().zip(WORDS) {
        let unary = matches!(opcode, 0x15 | 0x19);
        // POP leaves a nonzero retired word and one-short depth for the new operation.
        let initial = &seed[..if unary { 1 } else { 2 }];
        let program = compile(&[0x50, opcode]).unwrap();
        let publishers = program.termination_entry_pcs();
        let guard = if unary {
            vec![(0, 0x63)]
        } else {
            vec![(0, 0x13), (4, 0x63)]
        };
        let mut path = guard;
        path.push(((words - 9) * 4, 0x6f));
        let paid = funded_path(&path);
        for (limit, code, publisher, steps, live) in [
            (4, 3, publishers[2], OOG_CHARGE_PATH, 2),
            (10, 2, publishers[1], paid.as_slice(), 5),
        ] {
            let observed = pop_dup1::observe_guest(
                &program,
                initial,
                publisher,
                code,
                Some((48, steps)),
                &[],
                limit,
            );
            assert_eq!(observed.guest.stack(), &initial[..initial.len() - 1]);
            assert_eq!(observed.guest.exception_code(), code);
            assert_eq!(observed.guest.remaining_gas(), 0);
            assert_eq!(observed.body.executed_instructions, 10 + steps.len() as u64);
            assert_eq!(observed.termination.executed_instructions, 10);
            assert_eq!(
                observed.trace[5],
                GuestMetadata::new(
                    GuestExecutionStatus::Running,
                    code,
                    observed.guest.final_s1(),
                    limit,
                    live,
                    0
                )
                .encode()
            );
        }
    }
}

#[test]
fn comparison_bitwise_path_counts_and_successful_full_stack() {
    let mut full = vec![U256::MAX; 1024];
    for opcode in [0x10, 0x11, 0x12] {
        let program = compile(&[opcode]).unwrap();
        for limb in (0..4).rev() {
            // Opposing lower bits ensure the highest differing limb decides.
            let mut a = [u64::MAX; 4];
            a[limb] = 0;
            full[1023] = U256::from_limbs(a);
            let observed = pop_dup1::observe_guest(
                &program,
                &full,
                program.termination_entry_pcs()[0],
                0,
                None,
                &[],
                3,
            );
            let truth = match opcode {
                0x10 => true,
                0x11 => false,
                0x12 => limb != 3,
                _ => unreachable!(),
            };
            assert_eq!(observed.guest.stack().len(), 1023);
            assert_eq!(&observed.guest.stack()[..1022], &full[..1022]);
            assert_eq!(observed.guest.stack()[1022], U256::from(truth));
            assert_eq!(observed.body.executed_instructions, [30, 27, 23, 19][limb]);
            assert_eq!(observed.termination.executed_instructions, 9);
        }
        full[1023] = U256::MAX;
        let observed = pop_dup1::observe_guest(
            &program,
            &full,
            program.termination_entry_pcs()[0],
            0,
            None,
            &[],
            3,
        );
        assert_eq!(observed.guest.stack()[1022], U256::ZERO);
        assert_eq!(observed.body.executed_instructions, 30);
    }
    for (opcode, steps, depth, result) in [
        (0x14, 33, 1023, U256::ONE),
        (0x15, 23, 1024, U256::ZERO),
        (0x16, 27, 1023, U256::MAX),
        (0x17, 27, 1023, U256::MAX),
        (0x19, 21, 1024, U256::ZERO),
    ] {
        let program = compile(&[opcode]).unwrap();
        let observed = pop_dup1::observe_guest(
            &program,
            &full,
            program.termination_entry_pcs()[0],
            0,
            None,
            &[],
            3,
        );
        assert_eq!(observed.guest.stack().len(), depth);
        assert_eq!(observed.guest.stack()[depth - 1], result);
        assert_eq!(&observed.guest.stack()[..depth - 1], &full[..depth - 1]);
        assert_eq!(observed.body.executed_instructions, steps);
        assert_eq!(observed.termination.executed_instructions, 9);
    }
}

#[test]
fn comparison_bitwise_rejects_coherent_semantic_and_transfer_mutations() {
    let fragments = lower(&[0x12, 0x15]).unwrap();
    let publishers = publisher_inventory(&fragments);
    let check = |fragments: &[SymbolicFragment]| {
        let source = emit(fragments, &publishers);
        let image = assemble_image(&source).unwrap();
        verified_program(fragments, &publishers, source, image)
    };
    check(&fragments).unwrap();
    for (old, new) in [
        ("slt t2, t0, t1", "sltu t2, t0, t1"),
        ("slt t2, t0, t1", "slt t2, t1, t0"),
        ("addi t0, s0, 64", "addi t0, s0, 32"),
        ("sd zero, -56(s1)", "sd t2, -56(s1)"),
        ("ld t0, -8(s1)", "ld t0, -16(s1)"),
        ("addi s1, s1, -32", "addi s1, s1, 32"),
    ] {
        let mut mutant = fragments.clone();
        mutant[0].source = mutant[0].source.replace(old, new);
        assert_ne!(mutant[0].source, fragments[0].source);
        assert!(check(&mutant).is_err(), "{old} -> {new}");
    }
    // Skip the highest unequal limb's writeback while providing a matching declaration.
    let mut mutant = fragments.clone();
    mutant[0].source = mutant[0].source.replace(
        "bne t0, t1, guest_word_0_write",
        "bne t0, t1, guest_word_0_underflow",
    );
    for local in &mut mutant[0].local_transfers {
        if local.target_symbol == "guest_word_0_write" {
            local.target_symbol = "guest_word_0_underflow".to_owned();
        }
    }
    assert!(check(&mutant).is_err());
    // Cross-fragment entry with a coherent but illegal continuation.
    let mut mutant = fragments.clone();
    mutant[0].source = mutant[0]
        .source
        .replace("jal zero, guest_word_1", "jal zero, guest_word_0");
    for local in &mut mutant[0].local_transfers {
        if local.target_symbol == "guest_word_1" {
            local.target_symbol = "guest_word_0".to_owned();
        }
    }
    assert!(check(&mutant).is_err());
}

#[test]
fn shifts_reject_coherent_semantic_and_transfer_mutations() {
    for opcode in [0x1b, 0x1c] {
        let fragments = lower(&[opcode]).unwrap();
        let publishers = publisher_inventory(&fragments);
        let check = |fragments: &[SymbolicFragment]| {
            let source = emit(fragments, &publishers);
            let image = assemble_image(&source).unwrap();
            verified_program(fragments, &publishers, source, image)
        };
        check(&fragments).unwrap();
        for (old, new) in [
            ("andi t3, t0, 63", "andi t3, t0, 31"),
            ("srli t4, t0, 6", "srli t4, t0, 5"),
            ("slli t0", "srli t0"),
            ("sll t0, t0, t3", "srl t0, t0, t3"),
            ("srl t0, t0, t3", "sll t0, t0, t3"),
            ("addi s1, s1, -32", "addi s1, s1, 32"),
        ] {
            if !fragments[0].source.contains(old) {
                continue;
            }
            let mut mutant = fragments.clone();
            mutant[0].source = mutant[0].source.replace(old, new);
            assert_ne!(mutant[0].source, fragments[0].source);
            assert!(check(&mutant).is_err(), "{opcode:#04x}: {old} -> {new}");
        }
    }
}

#[test]
fn comparison_bitwise_exact_reservation_and_far_publishers() {
    // 237 words for all eight operations, 261877 words of padding,
    // and 29 publisher words fill the reservation excluding the sentinel.
    let mut code = OPS.to_vec();
    code.extend([0x19; 14]);
    code.extend([0x14; 7473]);
    let program = compile(&code).unwrap();
    assert_eq!(program.instruction_limit(), 262_143);
    for (gas, exception, body) in [(2, 3, 6), (3, 2, 10)] {
        let result = execute_guest_evm_bytecode(&code, gas).unwrap();
        assert_eq!(result.guest_result().exception_code(), exception);
        assert_eq!(result.guest_result().remaining_gas(), 0);
        assert_eq!(result.instruction_metrics().opcode_body(), body);
        assert_eq!(result.instruction_metrics().guest_termination(), 10);
    }
    code.push(0); // One additional machine word.
    assert!(compile(&code).is_err());
}

#[test]
fn comparison_bitwise_mixed_trace_never_repeats_physical_pc() {
    // Includes both old inline leaves and the new conditional fragments.
    let code = [
        0x60, 7, 0x60, 2, 0x01, 0x80, 0x60, 1, 0x03, 0x10, 0x15, 0x19, 0x80, 0x17, 0x60, 1, 0x16,
        0x60, 1, 0x14, 0x60, 2, 0x11, 0x60, 1, 0x12, 0x5f, 0x52, 0x60, 32, 0x5f, 0xf3,
    ];
    let program = compile(&code).unwrap();
    for gas in [100, 2, 16, 62] {
        let public = execute_guest_evm_bytecode_with_initial_stack(&code, &[], gas).unwrap();
        let mut executor = RvemuExecutor::new().unwrap();
        executor.load_code(program.machine_code()).unwrap();
        initialize_guest_state(&mut executor, gas).unwrap();
        executor
            .write_memory(program.exit_pc(), &0x0010_0073u32.to_le_bytes())
            .unwrap();
        let n = program.instruction_limit();
        let all: Vec<_> = (0..n)
            .map(|word| program.entry_pc() + 4 * word)
            .chain([program.exit_pc()])
            .collect();
        let mut visited = HashSet::new();
        let mut pc = program.entry_pc();
        let mut body = None;
        while pc != program.exit_pc() {
            if program.termination_entry_pcs().contains(&pc) {
                assert!(body.replace(visited.len() as u64).is_none());
            }
            assert!(visited.insert(pc), "repeated PC {pc:#x}");
            let stops: Vec<_> = all
                .iter()
                .copied()
                .filter(|&candidate| candidate != pc)
                .collect();
            let step = executor.execute_until(pc, &stops, 1).unwrap();
            assert_eq!(step.executed_instructions, 1);
            pc = step.exit_pc;
        }
        let body = body.unwrap();
        let total = visited.len() as u64;
        assert!(total <= n);
        assert_eq!(body, public.instruction_metrics().opcode_body());
        assert_eq!(
            total - body,
            public.instruction_metrics().guest_termination()
        );
    }
}
