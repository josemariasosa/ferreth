use super::*;
use crate::rv64::{
    guest::{write_evm_word, GUEST_METADATA_LIVE_REMAINING_OFFSET},
    memory::NATIVE_STACK_REGION,
};

const VALUE: U256 = U256::from_limbs([
    0x0123_4567_89ab_cdef,
    0x0000_7fff_f801_0001,
    0x8000_0000_0000_0001,
    0xab00_7f80_605a_5001,
]);

#[test]
fn push32_steps_preserve_the_allocation_except_for_the_four_successful_stores() {
    let code: Vec<_> = [0x7f]
        .into_iter()
        .chain(VALUE.to_be_bytes::<32>())
        .collect();
    let single = compile(&code).unwrap();
    let repeated = compile(&code.repeat(2)).unwrap();

    for (program, depth, limit, paths, exception, live_gas) in [
        (&single, 1, 3, &[0][..], 0, 0),
        (&single, 1023, 1 << 63, &[0][..], 0, (1 << 63) - 3),
        (&single, 1023, 2, &[3][..], 3, 2),
        (&single, 1024, 2, &[3][..], 3, 2),
        (&single, 1024, 7, &[1][..], 1, 4),
        (&repeated, 1023, 5, &[0, 3][..], 3, 2),
        (&repeated, 1023, 10, &[0, 1][..], 1, 4),
    ] {
        let mut executor = RvemuExecutor::new().unwrap();
        executor.load_code(program.machine_code()).unwrap();
        initialize_guest_state(&mut executor, limit).unwrap();

        let base = EVM_STACK_REGION.start();
        let s1 = IntegerRegister::EVM_STACK_NEXT_FREE;
        let mut next_free = base + 32 * depth;
        executor.write_register(s1, next_free);
        let reserved = [
            (IntegerRegister::EVM_STACK_BASE, base),
            (
                IntegerRegister::STACK_POINTER,
                NATIVE_STACK_REGION.end() - 32,
            ),
            (IntegerRegister::RETURN_ADDRESS, 0x1234_5670),
        ];
        for (reg, value) in reserved {
            executor.write_register(reg, value);
        }

        let mut expected = vec![0xa5; EVM_STACK_REGION.size() as usize + 64];
        executor.write_memory(base - 32, &expected).unwrap();
        let mut stack: Vec<_> = (1..=depth).map(U256::from).collect();
        for (index, &value) in stack.iter().enumerate() {
            write_evm_word(&mut executor, index, value).unwrap();
            expected[32 + 32 * index..64 + 32 * index].copy_from_slice(&value.to_le_bytes::<32>());
        }
        let mut actual = vec![0; expected.len()];
        let publishers = program.termination_entry_pcs();
        let publisher = publishers[match exception {
            0 => 0,
            1 => 1,
            3 => 2,
            _ => unreachable!(),
        }];
        let mut pc = program.entry_pc();

        for (index, path) in paths.iter().enumerate() {
            let start = program.entry_pc() + 248 * index as u64;
            let continuation = start + 248;
            let words: Vec<_> = match path {
                0 => (0..5).chain(6..61).collect(),
                1 => (0..5).chain(6..11).chain([61]).collect(),
                3 => (0..6).collect(),
                _ => unreachable!(),
            };
            for (i, &word) in words.iter().enumerate() {
                assert_eq!(pc, start + 4 * word);
                let next = words.get(i + 1).map_or(
                    if *path == 0 { continuation } else { publisher },
                    |next_word| start + 4 * next_word,
                );
                assert_eq!(
                    executor.execute(pc, next, 1).unwrap().executed_instructions,
                    1
                );
                if let Some(limb) = [22, 34, 46, 58].iter().position(|&store| store == word) {
                    let offset = 32 + (next_free - base) as usize + 8 * limb;
                    expected[offset..offset + 8]
                        .copy_from_slice(&VALUE.as_limbs()[limb].to_le_bytes());
                }
                if word == 59 {
                    next_free += 32;
                    stack.push(VALUE);
                }
                executor.read_memory(base - 32, &mut actual).unwrap();
                assert!(
                    actual == expected,
                    "stack bytes at PUSH32 {index}, word {word}"
                );
                assert_eq!(executor.read_register(s1), next_free);
                for (reg, value) in reserved {
                    assert_eq!(executor.read_register(reg), value);
                }
                pc = next;
            }
        }
        assert_eq!(pc, publisher);
        let mut gas = [0; 8];
        executor
            .read_memory(
                METADATA_REGION.start() + GUEST_METADATA_LIVE_REMAINING_OFFSET as u64,
                &mut gas,
            )
            .unwrap();
        assert_eq!(u64::from_le_bytes(gas), live_gas);

        let (termination, _) = observe_publication(
            &mut executor,
            program,
            publisher,
            if exception == 0 { 9 } else { 10 },
        );
        let guest = read_guest_result(&mut executor, &termination, limit).unwrap();
        assert_eq!(guest.exception_code(), exception);
        assert_eq!(guest.stack(), stack);
        assert_eq!(guest.final_s1(), next_free);
        assert_eq!(
            guest.remaining_gas(),
            if exception == 0 { live_gas } else { 0 }
        );
        executor.read_memory(base - 32, &mut actual).unwrap();
        assert!(actual == expected, "publisher changed stack bytes");
    }
}

#[test]
fn push32_preserves_unsupported_width_diagnostics() {
    for prefix in [&[][..], &[0x60, 1][..]] {
        let mut code = prefix.to_vec();
        code.push(0x5f);
        assert_eq!(
            compile(&code),
            Err(CompileError::Decode(DecodeError::UnsupportedOpcode {
                opcode: 0x5f,
                offset: prefix.len(),
            }))
        );
        for opcode in 0x61..=0x7e {
            code[prefix.len()] = opcode;
            let width = usize::from(opcode - 0x5f);
            for supplied in [width - 1, width] {
                code.resize(prefix.len() + 1 + supplied, 0);
                assert_eq!(
                    compile(&code),
                    Err(CompileError::UnsupportedInstruction {
                        opcode,
                        offset: prefix.len(),
                    })
                );
            }
        }
    }
}

fn replace_instructions(fragment: &mut SymbolicFragment, start: usize, replacement: &[&str]) {
    let mut lines: Vec<_> = fragment.source.lines().collect();
    for (line, &instruction) in lines
        .iter_mut()
        .filter(|line| line.starts_with("    "))
        .skip(start)
        .take(replacement.len())
        .zip(replacement)
    {
        *line = instruction;
    }
    fragment.source = lines.join("\n") + "\n";
}

// Keep the original publisher inventory when a mutation redirects its only
// reference. Check the declaration scan directly and then use the same final
// verification entry point as the compiler.
fn assert_corruption(
    fragments: &[SymbolicFragment],
    source: String,
    layer_one_error: Option<&str>,
    diagnostic: &str,
) {
    let publishers = [
        PublisherRole::Normal,
        PublisherRole::Overflow,
        PublisherRole::OutOfGas,
    ];
    let image = assemble_image(&source).unwrap();
    let address = |label: &str| image.label_address(label).unwrap();
    let mut declarations = Vec::new();
    for fragment in fragments {
        let entry = address(&fragment.entry_symbol);
        declarations.extend(
            fragment
                .local_transfers
                .iter()
                .map(|transfer| DeclaredTransfer {
                    site_pc: entry + 4 * transfer.site_word,
                    target_pc: address(&transfer.target_symbol),
                    kind: transfer.kind,
                }),
        );
        declarations.extend(
            fragment
                .external_references
                .iter()
                .map(|transfer| DeclaredTransfer {
                    site_pc: entry + 4 * transfer.site_word,
                    target_pc: address(transfer.role.label()),
                    kind: transfer.kind,
                }),
        );
    }
    let layer_one = verify_declared_transfers(image.bytes(), address("normal_exit"), &declarations);
    if let Some(expected) = layer_one_error {
        let error = layer_one.unwrap_err();
        assert!(error.contains(expected), "{error}");
    } else {
        layer_one.unwrap();
    }
    let error = verified_program(fragments, &publishers, source, image).unwrap_err();
    assert!(error.to_string().contains(diagnostic), "{error}");
}

fn lower_pair() -> Vec<SymbolicFragment> {
    let mut code: Vec<_> = [0x7f]
        .into_iter()
        .chain(VALUE.to_be_bytes::<32>())
        .collect();
    code.extend_from_within(..);
    code.push(0);
    lower(&code).unwrap()
}

#[test]
fn push32_verifies_literal_words_and_rejects_non_transfer_corruption() {
    // Mutate the second occurrence so a verifier that only checks the first
    // PUSH32 cannot pass the controls.
    let original = lower_pair();
    let publishers = publisher_inventory(&original);
    let compiled = compose(&original).unwrap();
    let first_limb = [
        0x0020_0293,
        0x00b2_9293,
        0x2342_8293,
        0x00b2_9293,
        0x2b32_8293,
        0x00b2_9293,
        0x6262_8293,
        0x00b2_9293,
        0x5792_8293,
        0x00b2_9293,
        0x5ef2_8293,
        0x0054_b023,
    ];
    words::assert_words(compiled.machine_code(), 248 + 44, &first_limb);
    let literal = first_limb.map(|word| format!("    .long {word:#010x}"));
    let mut fragments = original.clone();
    replace_instructions(
        &mut fragments[1],
        11,
        &literal.each_ref().map(String::as_str),
    );
    assert_eq!(
        compose(&fragments).unwrap().machine_code(),
        compiled.machine_code()
    );
    assert_eq!(
        compiled.termination_entry_pcs(),
        &[ENTRY_PC + 500, ENTRY_PC + 536, ENTRY_PC + 576]
    );

    for (index, instruction, diagnostic) in [
        (2, "sd t0, 0(s1)", "expected 0x02033283"),
        (3, "addi t2, zero, 2", "expected 0x00300393"),
        (6, "sub t0, t0, t1", "expected 0x407282b3"),
        (7, "sd t0, 40(t1)", "expected 0x02533023"),
        (8, "lui t0, 7", "expected 0x000082b7"),
        (9, "sd t0, 0(s1)", "expected 0x005402b3"),
        (11, "addi t0, zero, 3", "incorrect PUSH32 value"),
        (11, "addi t0, zero, 512", "invalid PUSH32 ADDI"),
        (11, "addi t1, zero, 2", "invalid PUSH32 ADDI"),
        (11, "addi t0, t0, 2", "invalid PUSH32 ADDI"),
        (13, "addi t0, t0, -1", "invalid PUSH32 ADDI"),
        (12, "slli t0, t0, 10", "invalid PUSH32 shift"),
        (12, ".long 0x04b29293", "invalid PUSH32 shift"),
        (22, "sd t0, 0(s0)", "invalid PUSH32 store"),
        (22, "sd t1, 0(s1)", "invalid PUSH32 store"),
        (34, "sd t0, 16(s1)", "invalid PUSH32 store"),
        (59, "addi s1, s1, 24", "expected 0x02048493"),
        (11, "add t0, zero, zero", "invalid PUSH32 ADDI"),
    ] {
        let mut fragments = original.clone();
        let instruction = format!("    {instruction}");
        replace_instructions(&mut fragments[1], index, &[&instruction]);
        assert_corruption(&fragments, emit(&fragments, &publishers), None, diagnostic);
    }

    let reversed = 0x0123_4567_89ab_cdef_u64.swap_bytes();
    let mut swapped = *VALUE.as_limbs();
    swapped.swap(0, 1);
    for limbs in [
        [
            reversed,
            VALUE.as_limbs()[1],
            VALUE.as_limbs()[2],
            VALUE.as_limbs()[3],
        ],
        swapped,
        [
            VALUE.as_limbs()[0],
            0xffff_7fff_f801_0001,
            VALUE.as_limbs()[2],
            VALUE.as_limbs()[3],
        ],
    ] {
        let mut fragments = original.clone();
        let code: Vec<_> = [0x7f]
            .into_iter()
            .chain(U256::from_limbs(limbs).to_be_bytes::<32>())
            .collect();
        let wrong = lower(&code).unwrap();
        let instructions: Vec<_> = wrong[0]
            .source
            .lines()
            .filter(|line| line.starts_with("    "))
            .collect();
        replace_instructions(&mut fragments[1], 11, &instructions[11..59]);
        assert_corruption(
            &fragments,
            emit(&fragments, &publishers),
            None,
            "incorrect PUSH32 value",
        );
    }

    let padded = lower(&[0x7f, 0xab]).unwrap();
    let wrong_code: Vec<_> = [0x7f]
        .into_iter()
        .chain(U256::from(0xab).to_be_bytes::<32>())
        .collect();
    let wrong = lower(&wrong_code).unwrap();
    assert_corruption(
        &padded,
        emit(&wrong, &publishers),
        None,
        "incorrect PUSH32 value",
    );

    for (instruction, diagnostic) in [
        ("    .long 0x00010001", "unsupported instruction width"),
        ("    jal zero, guest_stop", "unexpected control transfer"),
    ] {
        let mut fragments = original.clone();
        replace_instructions(&mut fragments[1], 11, &[instruction]);
        assert_corruption(
            &fragments,
            emit(&fragments, &publishers),
            Some(diagnostic),
            diagnostic,
        );
    }

    let source = emit(&original, &publishers);
    assert_corruption(
        &original,
        source.replace(
            "addi t0, zero, 1\n    sd t0, 8(t1)",
            "addi t0, zero, 3\n    sd t0, 8(t1)",
        ),
        None,
        "Overflow publisher",
    );
    assert_corruption(
        &original,
        source + "    addi zero, zero, 0\n",
        None,
        "unexpected image bytes",
    );
}

#[test]
fn push32_rejects_wrong_transfers_with_stale_and_matching_declarations() {
    let original = lower_pair();
    let publishers = publisher_inventory(&original);
    for (site, instruction, target, kind, publisher) in [
        (
            4,
            "bge t0, t2, guest_push32_1_gas_sufficient",
            "guest_push32_1_gas_sufficient",
            Transfer::Branch {
                funct3: 5,
                rs1: 5,
                rs2: 7,
            },
            None,
        ),
        (
            5,
            "jal zero, push1_stack_overflow_exit",
            "push1_stack_overflow_exit",
            Transfer::Jal { rd: 0 },
            Some(PublisherRole::Overflow),
        ),
        (
            10,
            "bgeu t0, s1, guest_push32_1_overflow",
            "guest_push32_1_overflow",
            Transfer::Branch {
                funct3: 7,
                rs1: 5,
                rs2: 9,
            },
            None,
        ),
        (
            10,
            "bgeu s1, t0, first_store",
            "first_store",
            Transfer::Branch {
                funct3: 7,
                rs1: 9,
                rs2: 5,
            },
            None,
        ),
        (
            60,
            "jal zero, normal_exit",
            "normal_exit",
            Transfer::Jal { rd: 0 },
            None,
        ),
        (
            61,
            "jal zero, out_of_gas_exit",
            "out_of_gas_exit",
            Transfer::Jal { rd: 0 },
            Some(PublisherRole::OutOfGas),
        ),
    ] {
        let mut fragments = original.clone();
        let instruction = format!("    {instruction}");
        replace_instructions(&mut fragments[1], site, &[&instruction]);
        if target == "first_store" {
            fragments[1].source = fragments[1].source.replacen(
                "    sd t0, 0(s1)",
                "first_store:\n    sd t0, 0(s1)",
                1,
            );
        }
        let source = emit(&fragments, &publishers);
        assert_corruption(&fragments, source.clone(), Some("expected"), "expected");
        if let Some(role) = publisher {
            fragments[1]
                .external_references
                .iter_mut()
                .find(|transfer| transfer.site_word == site as u64)
                .unwrap()
                .role = role;
        } else {
            let transfer = fragments[1]
                .local_transfers
                .iter_mut()
                .find(|transfer| transfer.site_word == site as u64)
                .unwrap();
            transfer.target_symbol = target.to_owned();
            transfer.kind = kind;
        }
        assert_corruption(&fragments, source, None, "expected");
    }
}

#[test]
#[ignore = "assembles multi-megabyte PUSH32 sources at the ABI image boundary"]
fn push32_capacity_boundary() {
    use std::collections::HashMap;

    use crate::{orchestrator::execute_guest_evm_bytecode, rv64::memory::EXIT_PC};
    use asm_rs::RelocKind;

    // Use the dense RF-035 input and the same mixed cycle:
    // PUSH32, DUP1, PUSH1 1, ADD, SUB, GAS, POP, POP.
    let value = U256::from_limbs([
        0x0123_4567_89ab_cdef,
        0xaaaa_aaaa_aaaa_aaaa,
        0x5555_5555_5555_5555,
        u64::MAX,
    ]);
    let repeated: Vec<_> = [0x7f]
        .into_iter()
        .chain(value.to_be_bytes::<32>())
        .collect();
    let mixed = [
        repeated.as_slice(),
        &[0x80, 0x60, 1, 0x01, 0x03, 0x5a, 0x50, 0x50],
    ]
    .concat();
    for (name, cycle, prediction, cycle_bytes) in [
        ("repeated", repeated, 4_227, 248),
        ("mixed", mixed, 1_048, 1_000),
    ] {
        for stop in [false, true] {
            let input = |count| {
                let mut bytes = cycle.repeat(count);
                bytes.extend(stop.then_some(0));
                bytes
            };
            let capacity_error = |error: &CompileError| {
                matches!(
                    error,
                    CompileError::Layout(LayoutError::CodeOverlapsExitSlot { .. })
                )
            };
            // Start at the fixture prediction and locate the actual adjacent
            // pair. Treat unrelated compiler errors as failures.
            let mut accepted = prediction;
            let mut program = loop {
                match compile_evm_bytecode(&input(accepted)) {
                    Ok(program) => break program,
                    Err(error) => {
                        assert!(capacity_error(&error), "{error}");
                        accepted -= 1;
                    }
                }
            };
            let rejection = loop {
                match compile_evm_bytecode(&input(accepted + 1)) {
                    Ok(next) => {
                        accepted += 1;
                        program = next;
                    }
                    Err(error) => {
                        assert!(capacity_error(&error), "{error}");
                        break error;
                    }
                }
            };

            let image = assemble_image(program.assembly()).unwrap();
            assert_eq!(image.bytes(), program.machine_code());
            assert!(image.len() as u64 <= EXIT_PC - ENTRY_PC);
            assert_eq!(
                rejection,
                CompileError::Layout(LayoutError::CodeOverlapsExitSlot {
                    code_end: ENTRY_PC + image.len() as u64 + cycle_bytes,
                })
            );
            let labels = image.labels().len();
            let step_bound = (image.len() / 4) as u64;
            let first_oog_delta = program.termination_entry_pcs().last().unwrap() - (ENTRY_PC + 20);
            let addresses: HashMap<_, _> = image
                .labels()
                .iter()
                .map(|(label, pc)| (label.as_str(), *pc))
                .collect();
            let mut branch = (i64::MAX, i64::MIN);
            let mut jal = (i64::MAX, i64::MIN);
            for relocation in image.relocations() {
                let range = match relocation.kind {
                    RelocKind::RvBranch12 => &mut branch,
                    RelocKind::RvJal20 => &mut jal,
                    other => panic!("unexpected relocation: {other:?}"),
                };
                let site = ENTRY_PC + relocation.offset as u64;
                let target = addresses[relocation.label.as_str()];
                let delta = target as i64 - site as i64 + relocation.addend;
                range.0 = range.0.min(delta);
                range.1 = range.1.max(delta);
            }
            assert!((1..=4_092).contains(&branch.0) && (branch.0..=4_092).contains(&branch.1));
            assert!((1..=1_048_572).contains(&jal.0) && (jal.0..=1_048_572).contains(&jal.1));
            println!(
                "PUSH32 {name} stop={stop} predicted={prediction} accepted={accepted} \
                 image_bytes={} labels={labels} first_oog_delta={first_oog_delta} \
                 branch={branch:?} jal={jal:?} step_bound={step_bound}",
                image.len()
            );
            println!(
                "PUSH32 {name} stop={stop} rejected={}: {rejection}",
                accepted + 1
            );

            let full = vec![value; EVM_STACK_CAPACITY as usize];
            let (funded_budget, funded_code, funded_stack) = if name == "repeated" {
                (3 * (EVM_STACK_CAPACITY + 1) + 4, 1, full.as_slice())
            } else {
                (21 * accepted as u64, 0, &[][..])
            };
            let bytecode = input(accepted);
            for (budget, code, stack) in
                [(0, 3, &[][..]), (funded_budget, funded_code, funded_stack)]
            {
                let run = execute_guest_evm_bytecode(&bytecode, budget).unwrap();
                assert_eq!(run.machine_code(), program.machine_code());
                let guest = run.guest_result();
                let status = if code == 0 {
                    GuestExecutionStatus::Normal
                } else {
                    GuestExecutionStatus::GuestException
                };
                assert_eq!(guest.status(), status);
                assert_eq!(guest.exception_code(), code);
                assert_eq!(guest.stack(), stack);
                assert_eq!(
                    guest.final_s1(),
                    EVM_STACK_REGION.start() + stack.len() as u64 * EVM_WORD_SIZE
                );
                assert_eq!(guest.remaining_gas(), 0);
                assert_eq!(guest.gas_used(), budget);
                let metrics = run.instruction_metrics();
                let body = metrics.opcode_body();
                let publisher = metrics.guest_termination();
                let total = metrics.total();
                assert_eq!(total, body + publisher);
                assert!(total <= step_bound);
                println!(
                    "PUSH32 {name} stop={stop} budget={budget} status={status:?} code={code} \
                     depth={} remaining=0 RV64={body}+{publisher}={total}",
                    stack.len()
                );
            }
        }
    }
}
