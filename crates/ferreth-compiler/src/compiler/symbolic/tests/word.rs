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
        let check =
            |fragments: &[SymbolicFragment]| {
                let source = emit(fragments, &publishers);
                let image = assemble_image(&source).unwrap();
                // Independently establish that all mutated transfer declarations
                // still match their encoded sites, kinds and targets.
                let label = |name| image.label_address(name).unwrap();
                let fragment = &fragments[0];
                let entry = label(&fragment.entry_symbol);
                let declarations: Vec<_> =
                    fragment
                        .local_transfers
                        .iter()
                        .map(|local| DeclaredTransfer {
                            site_pc: entry + 4 * local.site_word,
                            target_pc: label(&local.target_symbol),
                            kind: local.kind,
                        })
                        .chain(fragment.external_references.iter().map(|external| {
                            DeclaredTransfer {
                                site_pc: entry + 4 * external.site_word,
                                target_pc: label(external.role.label()),
                                kind: external.kind,
                            }
                        }))
                        .collect();
                verify_declared_transfers(
                    image.bytes(),
                    label(PublisherRole::Normal.label()),
                    &declarations,
                )
                .unwrap();
                verified_program(fragments, &publishers, source, image)
            };
        check(&fragments).unwrap();
        let (primary, opposite, carry, first, second) = if opcode == 0x1b {
            (
                "sll t0, t0, t3",
                "srl t0, t0, t3",
                "srl t1, t1, t6",
                "ld t0, -48(s1)\n    sd t0, -40(s1)",
                "ld t0, -56(s1)\n    sd t0, -48(s1)",
            )
        } else {
            (
                "srl t0, t0, t3",
                "sll t0, t0, t3",
                "sll t1, t1, t6",
                "ld t0, -56(s1)\n    sd t0, -64(s1)",
                "ld t0, -48(s1)\n    sd t0, -56(s1)",
            )
        };
        let ordered = format!("{first}\n    {second}");
        let reordered = format!("{second}\n    {first}");
        for (old, new) in [
            ("addi t0, s0, 64", "addi t0, s0, 32"),
            ("ld t1, -24(s1)", "ld t1, -32(s1)"),
            ("sltiu t1, t0, 256", "sltiu t1, t0, 255"),
            ("andi t3, t0, 63", "andi t3, t0, 31"),
            ("srli t4, t0, 6", "srli t4, t0, 5"),
            (primary, opposite),
            (
                carry,
                if opcode == 0x1b {
                    "sll t1, t1, t6"
                } else {
                    "srl t1, t1, t6"
                },
            ),
            ("sub t6, t6, t3", "sub t6, t3, t6"),
            ("or t0, t0, t1", "or t0, t0, zero"),
            ("ld t0, -64(s1)", "ld t0, -56(s1)"),
            ("ld t1, -48(s1)", "ld t1, -40(s1)"),
            ("sd t0, -64(s1)", "sd t0, -56(s1)"),
            ("sd zero, -64(s1)", "sd t0, -64(s1)"),
            ("addi t0, zero, 0", "addi t0, zero, 1"),
            ("addi s1, s1, -32", "addi s1, s1, 32"),
            (&ordered, &reordered),
        ] {
            let mut mutant = fragments.clone();
            mutant[0].source = mutant[0].source.replacen(old, new, 1);
            assert_ne!(mutant[0].source, fragments[0].source, "{old}");
            assert!(check(&mutant).is_err(), "{opcode:#04x}: {old} -> {new}");
        }
        for (old, new) in [
            ("andi t3, t0, 63", "andi t3, t0, 31"),
            ("srli t4, t0, 6", "srli t4, t0, 5"),
            (primary, opposite),
            ("addi s1, s1, -32", "addi s1, s1, 32"),
        ] {
            let mut mutant = fragments.clone();
            mutant[0].source = mutant[0].source.replace(old, new);
            assert_ne!(mutant[0].source, fragments[0].source);
            assert!(check(&mutant).is_err(), "{opcode:#04x}: all {old} -> {new}");
        }
        // Mutate a branch predicate along with its declaration.
        let mut mutant = fragments.clone();
        mutant[0].source = mutant[0].source.replace("bltu s1, t0,", "bgeu s1, t0,");
        let guard = mutant[0]
            .local_transfers
            .iter_mut()
            .find(|local| local.site_word == 9)
            .unwrap();
        guard.kind = Transfer::Branch {
            funct3: 7,
            rs1: 9,
            rs2: 5,
        };
        assert!(check(&mutant).is_err(), "reversed depth guard");

        // Redirect individual forward edges with coherent source and
        // declaration changes. Each target is an actual instruction.
        for (site, instruction, old, new) in [
            (9, "bltu s1, t0,", "underflow", "shift_q0"),
            (16, "bne t2, zero,", "shift_over", "shift_join"),
            (18, "beq t1, zero,", "shift_over", "shift_q3"),
            (21, "beq t4, zero,", "shift_q0", "shift_q1"),
            (23, "beq t4, t5,", "shift_q1", "shift_q2"),
            (25, "beq t4, t5,", "shift_q2", "shift_q3"),
            (26, "jal zero,", "shift_q3", "shift_over"),
            (27, "bne t3, zero,", "shift_0_bits", "shift_1_bits"),
            (36, "jal zero,", "shift_join", "underflow"),
        ] {
            let old = format!("guest_word_0_{old}");
            let new = format!("guest_word_0_{new}");
            let mut mutant = fragments.clone();
            // Identify this occurrence by its declared site, then replace
            // the corresponding transfer (some JAL text occurs repeatedly).
            let declaration = mutant[0]
                .local_transfers
                .iter_mut()
                .find(|local| local.site_word == site)
                .unwrap();
            assert_eq!(declaration.target_symbol, old);
            declaration.target_symbol = new.clone();
            let old_line = format!("{instruction} {old}");
            let new_line = format!("{instruction} {new}");
            // The q2 comparison is the second BEQ with t4,t5, but its
            // target symbol makes the line unique.
            mutant[0].source = mutant[0].source.replacen(&old_line, &new_line, 1);
            assert_ne!(mutant[0].source, fragments[0].source);
            assert!(
                check(&mutant).is_err(),
                "opcode {opcode:#04x} transfer word {site}"
            );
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

#[test]
fn shifts_reject_wrong_primary_shift_at_one_limb() {
    let mut fragments = lower(&[0x1b]).unwrap();
    let publishers = publisher_inventory(&fragments);
    // Corrupt only q=0's most significant result limb, leaving every
    // transfer and all other primary and carry shifts intact.
    fragments[0].source = fragments[0]
        .source
        .replacen("sll t0, t0, t3", "srl t0, t0, t3", 1);
    let source = emit(&fragments, &publishers);
    let image = assemble_image(&source).unwrap();
    let original = compile(&[0x1b]).unwrap();
    let shift_site = 40 * 4;
    assert_eq!(
        &original.machine_code()[shift_site..shift_site + 4],
        &0x01c2_92b3u32.to_le_bytes()
    );
    assert_eq!(
        &image.bytes()[shift_site..shift_site + 4],
        &0x01c2_d2b3u32.to_le_bytes()
    );
    let result = verified_program(&fragments, &publishers, source, image);
    if let Ok(program) = result {
        let seed = [U256::from_limbs([0, 0, 0, 2]), U256::ONE];
        let observed = pop_dup1::observe_guest(
            &program,
            &seed,
            program.termination_entry_pcs()[0],
            0,
            None,
            &[],
            3,
        );
        panic!(
            "accepted malformed SHL: seed={seed:?}, expected={:?}, actual={:?}, gas={}",
            U256::from_limbs([0, 0, 0, 4]),
            observed.guest.stack(),
            observed.guest.remaining_gas()
        );
    } else {
        let error = result.unwrap_err().to_string();
        assert!(
            error.contains("word 0x01c2d2b3, expected 0x01c292b3"),
            "{error}"
        );
        println!("{error}");
    }
}

#[test]
fn shifts_exact_control_paths_and_failure_preservation() {
    // Independent physical paths, in full-fragment word indices.
    // Dispatch ends at the selected quotient branch (or default JAL).
    // Exact multiples of 64 take the copy path, all other valid counts
    // enter the complement path. Upper and low count saturation differ.
    let charge = [0, 1, 2, 3, 4, 6, 7];
    let paths = [
        (U256::from(0), 21, 27..37),
        (U256::from(1), 21, 37..61),
        (U256::from(64), 23, 61..70),
        (U256::from(65), 23, 70..90),
        (U256::from(128), 25, 90..98),
        (U256::from(129), 25, 98..114),
        (U256::from(192), 26, 114..121),
        (U256::from(193), 26, 121..133),
        (U256::from(256), 18, 133..138),
        (U256::from_limbs([1, 0, 1, 0]), 16, 133..138),
    ];
    let value = U256::from_limbs([
        0x0123_4567_89ab_cdef,
        0xfedc_ba98_7654_3210,
        0xaaaa_5555_aaaa_5555,
        0x8000_0000_0000_0001,
    ]);
    for opcode in [0x1b, 0x1c] {
        let program = compile(&[opcode]).unwrap();
        for (count, dispatch_end, case) in paths.clone() {
            let seed = [U256::MAX, value, count];
            let expected = if count >= U256::from(256) {
                U256::ZERO
            } else if opcode == 0x1b {
                value << count.to::<usize>()
            } else {
                value >> count.to::<usize>()
            };
            let mut executor = RvemuExecutor::new().unwrap();
            executor.load_code(program.machine_code()).unwrap();
            initialize_guest_state(&mut executor, 3).unwrap();
            for (slot, &word) in seed.iter().enumerate() {
                crate::rv64::guest::write_evm_word(&mut executor, slot, word).unwrap();
            }
            executor.write_register(
                IntegerRegister::EVM_STACK_NEXT_FREE,
                EVM_STACK_REGION.start() + 3 * EVM_WORD_SIZE,
            );

            let mut path: Vec<u64> = charge.into_iter().chain(8..=dispatch_end).collect();
            // The residual-bit guard executes before branching over the copy path.
            if count < U256::from(256) && count.to::<u64>() % 64 != 0 {
                path.push([27, 61, 90, 114][count.to::<usize>() / 64]);
            }
            path.extend(case);
            path.extend([138, 139, 141]); // update, continuation, normal publisher
            assert!(path.windows(2).all(|pair| pair[0] < pair[1]));
            for pair in path.windows(2) {
                let pc = program.entry_pc() + 4 * pair[0];
                let next = program.entry_pc() + 4 * pair[1];
                let step = executor.execute(pc, next, 1).unwrap();
                assert_eq!(
                    step,
                    ExecutionReport {
                        exit_pc: next,
                        executed_instructions: 1
                    }
                );
            }
            let observed = pop_dup1::observe_guest(
                &program,
                &seed,
                program.termination_entry_pcs()[0],
                0,
                None,
                &[],
                3,
            );
            assert_eq!(observed.guest.stack(), &[U256::MAX, expected]);
            assert_eq!(observed.body.executed_instructions, path.len() as u64 - 1);
            assert_eq!(observed.termination.executed_instructions, 9);
            assert_eq!(observed.guest.remaining_gas(), 0);
            assert!(observed.body.executed_instructions + 9 <= program.instruction_limit());
            // The stepped execution must reach the same result and preserve the retired count.
            assert_eq!(
                crate::rv64::guest::read_evm_word(&mut executor, 0).unwrap(),
                U256::MAX
            );
            assert_eq!(
                crate::rv64::guest::read_evm_word(&mut executor, 1).unwrap(),
                expected
            );
            assert_eq!(
                crate::rv64::guest::read_evm_word(&mut executor, 2).unwrap(),
                count
            );
            assert_eq!(
                executor.read_register(IntegerRegister::EVM_STACK_NEXT_FREE),
                EVM_STACK_REGION.start() + 2 * EVM_WORD_SIZE
            );
        }

        let program = compile(&[0x50, opcode]).unwrap();
        let paid = funded_path(&[(0, 0x13), (4, 0x63), (132 * 4, 0x6f)]);
        for (limit, exception, publisher, steps, live) in [
            (4, 3, 2, OOG_CHARGE_PATH, 2),
            (10, 2, 1, paid.as_slice(), 5),
        ] {
            let seed = [value, U256::MAX];
            let observed = pop_dup1::observe_guest(
                &program,
                &seed,
                program.termination_entry_pcs()[publisher],
                exception,
                Some((48, steps)),
                &[],
                limit,
            );
            assert_eq!(observed.guest.stack(), &[value]);
            assert_eq!(observed.guest.remaining_gas(), 0);
            assert_eq!(observed.guest.exception_code(), exception);
            assert_eq!(observed.body.executed_instructions, 10 + steps.len() as u64);
            assert_eq!(observed.termination.executed_instructions, 10);
            assert_eq!(
                observed.trace[5],
                GuestMetadata::new(
                    GuestExecutionStatus::Running,
                    exception,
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
fn shifts_reject_coherent_continuation_bypass() {
    for code in [[0x1b, 0x1c, 0x1b], [0x1c, 0x1b, 0x1c]] {
        let mut fragments = lower(&code).unwrap();
        let publishers = publisher_inventory(&fragments);
        let source = emit(&fragments, &publishers);
        let image = assemble_image(&source).unwrap();
        verified_program(&fragments, &publishers, source, image).unwrap();

        // The first completion jumps past a full occurrence. The graph
        // remains acyclic and the declaration names the same target.
        fragments[0].source = fragments[0]
            .source
            .replace("jal zero, guest_word_1", "jal zero, guest_word_2");
        let continuation = fragments[0]
            .local_transfers
            .iter_mut()
            .find(|local| local.site_word == 139)
            .unwrap();
        assert_eq!(continuation.target_symbol, "guest_word_1");
        continuation.target_symbol = "guest_word_2".to_owned();
        let source = emit(&fragments, &publishers);
        let image = assemble_image(&source).unwrap();
        let error = verified_program(&fragments, &publishers, source, image)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains(&format!(
                "targets {:#x}, expected {:#x}",
                ENTRY_PC + 2 * 141 * 4,
                ENTRY_PC + 141 * 4,
            )),
            "{error}"
        );
    }
}

#[test]
fn combined_word_exact_reservation_and_far_publishers() {
    // Two shift fragments, two DUP16s, SWAP16, all eight other word
    // operations and all four publishers occupy 636 words. Fill the rest
    // with independently sized NOT/EQ bodies.
    let mut code = vec![0x1b, 0x8f, 0x8f, 0x9f, 0x1c];
    code.extend(OPS);
    code.extend([0x19; 4]);
    code.extend([0x14; 7469]);
    let program = compile(&code).unwrap();
    assert_eq!(program.instruction_limit(), 262_143);
    for (gas, exception, steps) in [(2, 3, 6), (3, 2, 10)] {
        let result = execute_guest_evm_bytecode(&code, gas).unwrap();
        assert_eq!(result.guest_result().exception_code(), exception);
        assert!(result.guest_result().stack().is_empty());
        assert_eq!(result.guest_result().remaining_gas(), 0);
        assert_eq!(result.instruction_metrics().opcode_body(), steps);
        assert_eq!(result.instruction_metrics().guest_termination(), 10);
    }
    // SHL retires the count, the first DUP16 refills the stack, and the
    // next DUP16 crosses gas/capacity precedence at the distant publisher.
    let mut initial = (1..=1024).map(U256::from).collect::<Vec<_>>();
    initial[1023] = U256::ONE;
    let mut expected = initial[..1023].to_vec();
    expected[1022] <<= 1;
    expected.push(expected[1007]);
    for (gas, exception, steps) in [(8, 3, 76), (9, 1, 83)] {
        let result = execute_guest_evm_bytecode_with_initial_stack(&code, &initial, gas).unwrap();
        assert_eq!(result.guest_result().exception_code(), exception);
        assert_eq!(result.guest_result().stack(), expected);
        assert_eq!(result.guest_result().remaining_gas(), 0);
        assert_eq!(result.instruction_metrics().opcode_body(), steps);
        assert_eq!(result.instruction_metrics().guest_termination(), 10);
    }
    code.push(0);
    assert!(matches!(compile(&code), Err(CompileError::Layout(_))));
}
