use std::collections::HashSet;

use alloy_primitives::U256;
use asm_rs::Arch;

use super::{
    binding::transfer_site_pc,
    composition::{assemble_image, emit, publisher_inventory},
    lowering::stop_fragment,
    *,
};
use crate::{
    compiler::compile_evm_bytecode,
    execution::random_u256,
    rv64::{
        executor::{ExecutionReport, IntegerRegister, Rv64Executor, RvemuExecutor},
        guest::{
            initialize_guest_state, read_guest_result, GuestExecutionStatus, GuestMetadata,
            GuestResult, GUEST_METADATA_ENCODED_SIZE,
        },
        memory::{
            LayoutError, ENTRY_PC, EVM_STACK_CAPACITY, EVM_STACK_REGION, EVM_WORD_SIZE,
            METADATA_REGION, RV64_INSTRUCTION_SIZE,
        },
        opcodes::{
            add::generate_symbolic_add, dup::generate_symbolic_dup1, pop::generate_symbolic_pop,
            push::generate_symbolic_push1, sub::generate_symbolic_sub,
        },
        verify::{
            verify_declared_transfers, verify_final_image, DeclaredTransfer, PublisherLayout,
            Transfer, VerifiedImage,
        },
    },
    DecodeError, DecodedInstruction,
};

fn bytecode(immediates: &[u8], stop: bool) -> Vec<u8> {
    immediates
        .iter()
        .flat_map(|&value| [0x60, value])
        .chain(stop.then_some(0))
        .collect()
}

fn assert_layout(candidate: &CompiledRv64Program, pushes: usize, stop: bool) {
    let normal = ENTRY_PC + 76 * pushes as u64 + 4 * u64::from(stop);
    if stop {
        words::assert_words(candidate.machine_code(), 76 * pushes, &[0x0040_006f]);
    }
    let has_pushes = pushes > 0;
    let expected_publishers = if has_pushes {
        vec![normal, normal + 36, normal + 76]
    } else {
        vec![normal]
    };
    assert_eq!(candidate.termination_entry_pcs(), expected_publishers);
    assert_eq!(
        candidate.machine_code().len(),
        76 * pushes + 4 * usize::from(stop) + 36 + 80 * usize::from(has_pushes)
    );
    assert_eq!(candidate.normal_termination_instructions(), 9);
    assert_eq!(
        candidate.exceptional_termination_instructions(),
        20 * u64::from(has_pushes)
    );
    let round_trip = assemble_image(candidate.assembly()).unwrap();
    assert_eq!(round_trip.base_address(), candidate.entry_pc());
    assert_eq!(round_trip.bytes(), candidate.machine_code());
    assert_eq!(
        round_trip.labels().len(),
        pushes * 4 + usize::from(stop) + 1 + 2 * usize::from(has_pushes)
    );
}

fn make_fragments(immediates: &[u8], stop: bool) -> Vec<SymbolicFragment> {
    immediates
        .iter()
        .copied()
        .enumerate()
        .map(|(index, immediate)| generate_symbolic_push1(immediate, immediate, index))
        .chain(stop.then(stop_fragment))
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
struct Observation {
    body: ExecutionReport,
    termination: ExecutionReport,
    trace: Vec<[u8; GUEST_METADATA_ENCODED_SIZE]>,
    guest: GuestResult,
}

fn observe(
    program: &CompiledRv64Program,
    initial: &[U256],
    pushes: usize,
    failing_push: Option<usize>,
) -> Observation {
    let fault = failing_push.map(|index| (76 * index as u64, METERED_OVERFLOW));
    let limit = 3 * failing_push.map_or(pushes, |index| index + 1) as u64;
    let code = u64::from(fault.is_some());
    pop_dup1::observe_guest(
        program,
        initial,
        program.termination_entry_pcs()[code as usize],
        code,
        fault,
        &[],
        limit,
    )
}

const METERED_OVERFLOW: &[(u64, u32)] = &[
    (0, 0x13),
    (4, 0x13),
    (8, 0x03),
    (12, 0x13),
    (16, 0x63),
    (24, 0x33),
    (28, 0x23),
    (32, 0x37),
    (36, 0x33),
    (40, 0x63),
    (72, 0x6f),
];

// Use offsets before the gas charge words are inserted.
fn unmetered_charge_sites(input: &[u8]) -> Vec<(u64, u64)> {
    let mut at = 0;
    decode_detailed(input)
        .unwrap()
        .into_iter()
        .filter_map(|op| {
            let (width, cost) = match op {
                DecodedInstruction::Push { .. } => (44, 3),
                DecodedInstruction::Pop { .. } => (16, 2),
                DecodedInstruction::Dup1 { .. } => (64, 3),
                DecodedInstruction::Dup { .. } => (68, 3),
                DecodedInstruction::Swap { .. } => (80, 3),
                DecodedInstruction::Add { .. } | DecodedInstruction::Sub { .. } => (172, 3),
                DecodedInstruction::Stop { .. } => return None,
                DecodedInstruction::Gas { .. }
                | DecodedInstruction::Caller { .. }
                | DecodedInstruction::CallValue { .. }
                | DecodedInstruction::CallDataLoad { .. }
                | DecodedInstruction::CallDataSize { .. }
                | DecodedInstruction::Mstore { .. }
                | DecodedInstruction::Mload { .. }
                | DecodedInstruction::Return { .. }
                | DecodedInstruction::Word { .. } => {
                    panic!("GAS, frame-input, memory and word operations are outside the stack and arithmetic fixtures")
                }
            };
            let site = at;
            at += width;
            Some((site, cost))
        })
        .collect()
}

fn funded_path(path: &[(u64, u32)]) -> Vec<(u64, u32)> {
    FUNDED_CHARGE_PATH
        .iter()
        .copied()
        .chain(path.iter().map(|&(offset, opcode)| (offset + 32, opcode)))
        .collect()
}

fn observe_publication(
    executor: &mut RvemuExecutor,
    program: &CompiledRv64Program,
    entry: u64,
    words: u64,
) -> (ExecutionReport, Vec<[u8; GUEST_METADATA_ENCODED_SIZE]>) {
    // Check the publisher stores independently of the prefix snapshots,
    // which do not include the success reason.
    let stores = if words == 9 {
        [(8, 0x0093_3823), (24, 0x0453_3023), (28, 0x0053_3023)]
    } else {
        [(8, 0x0093_3823), (16, 0x0053_3423), (32, 0x0053_3023)]
    };
    let entry_offset = (entry - program.entry_pc()) as usize;
    for (offset, expected) in stores {
        let start = entry_offset + offset;
        let word = u32::from_le_bytes(program.machine_code()[start..start + 4].try_into().unwrap());
        assert_eq!(
            word,
            expected,
            "publisher store at {:#x}",
            entry + offset as u64
        );
    }
    let read_metadata = |executor: &mut RvemuExecutor| {
        let mut bytes = [0; GUEST_METADATA_ENCODED_SIZE];
        executor
            .read_memory(METADATA_REGION.start(), &mut bytes)
            .unwrap();
        bytes
    };
    let mut trace = vec![read_metadata(executor)];
    let mut pc = entry;
    for index in 1..=words {
        let next = if index == words {
            program.exit_pc()
        } else {
            pc + 4
        };
        let step = executor.execute(pc, next, 1).unwrap();
        assert_eq!(
            step,
            ExecutionReport {
                exit_pc: next,
                executed_instructions: 1
            }
        );
        trace.push(read_metadata(executor));
        pc = step.exit_pc;
    }
    (
        ExecutionReport {
            exit_pc: pc,
            executed_instructions: words,
        },
        trace,
    )
}

fn assert_result(observed: &Observation, expected_stack: &[U256], overflow: bool, body_words: u64) {
    assert_guest_result(observed, expected_stack, u64::from(overflow), body_words);
}

fn assert_guest_result(
    observed: &Observation,
    expected_stack: &[U256],
    code: u64,
    body_words: u64,
) {
    use GuestExecutionStatus::{GuestException, Normal, Running};
    let base = EVM_STACK_REGION.start();
    let s1 = base + EVM_WORD_SIZE * expected_stack.len() as u64;
    let (status, publisher_words) = if code != 0 {
        (GuestException, 10)
    } else {
        (Normal, 9)
    };
    assert_eq!(observed.guest.status(), status);
    assert_eq!(observed.guest.exception_code(), code);
    assert_eq!(observed.guest.stack(), expected_stack);
    assert_eq!(observed.guest.final_s1(), s1);
    let limit = observed.guest.gas_limit();
    assert_eq!(observed.guest.remaining_gas(), 0);
    assert_eq!(observed.guest.gas_used(), limit);
    assert_eq!(observed.body.executed_instructions, body_words);
    assert_eq!(observed.termination.executed_instructions, publisher_words);

    // Initial metadata comes from guest initialization. The wire bytes change
    // after the pointer, exception-code and status stores at their ABI steps.
    let mut trace = vec![GuestMetadata::new(Running, 0, base, limit, 0, 0).encode(); 3];
    trace.resize(
        if code != 0 { 5 } else { 8 },
        GuestMetadata::new(Running, 0, s1, limit, 0, 0).encode(),
    );
    if code != 0 {
        trace.extend([GuestMetadata::new(Running, code, s1, limit, 0, 0).encode(); 4]);
    }
    trace.extend([GuestMetadata::new(status, code, s1, limit, 0, 0).encode(); 2]);
    assert_eq!(observed.trace, trace);
    println!("status={status:?} code={code} depth={} s1={s1:#x} publisher={:#x} RV64={body_words}+{publisher_words}={} metadata={:02x?}", expected_stack.len(), observed.body.exit_pc, body_words + publisher_words, observed.trace);
}

fn full_stack() -> Vec<U256> {
    let mut seed = 42;
    (0..EVM_STACK_CAPACITY)
        .map(|_| random_u256(&mut seed))
        .collect()
}

#[test]
fn public_publisher_inventory_counts_resident_exceptional_bodies() {
    let cases = [
        (&[][..], 0u64),
        (&[0x00][..], 0),
        (&[0x60, 1][..], 20),
        (&[0x50][..], 20),
        (&[0x60, 1, 0x50][..], 30),
    ];
    for (bytecode, expected) in cases {
        let compiled = compile_evm_bytecode(bytecode).unwrap();
        assert_eq!(
            compiled.exceptional_termination_instructions(),
            expected,
            "input={bytecode:02x?}"
        );
    }
}

#[test]
fn short_push_programs_preserve_layout_and_execution() {
    for immediates in [
        &[][..],
        &[0],
        &[2],
        &[5],
        &[255],
        &[2, 3],
        &[5, 3],
        &[0, 127, 128, 255, 96],
    ] {
        for stop in [false, true] {
            let input = bytecode(immediates, stop);
            let fragments = make_fragments(immediates, stop);
            let candidate = compile_evm_bytecode(&input).unwrap();
            assert_eq!(candidate, compose(&fragments).unwrap());
            let pushes = immediates.len();
            for (index, &immediate) in immediates.iter().enumerate() {
                words::assert_push_body(candidate.machine_code(), 76 * index + 32, immediate);
            }
            assert_layout(&candidate, pushes, stop);
            let normal = observe(&candidate, &[], pushes, None);
            let expected: Vec<_> = immediates.iter().copied().map(U256::from).collect();
            assert_result(
                &normal,
                &expected,
                false,
                17 * pushes as u64 + u64::from(stop),
            );
        }
    }
}

#[test]
fn frontend_preserves_truncated_push_and_first_stop() {
    for (input, canonical, value, stop) in [
        (&[0x60][..], &[0x60, 0][..], 0, false),
        (&[0x60, 0xff, 0, 0xfe, 0x60], &[0x60, 0xff, 0], 255, true),
    ] {
        let candidate = compile(input).unwrap();
        assert_eq!(candidate, compile(canonical).unwrap());
        assert_layout(&candidate, 1, stop);
        words::assert_push_body(candidate.machine_code(), 32, value);
        let actual = observe(&candidate, &[], 1, None);
        assert_result(&actual, &[U256::from(value)], false, 17 + u64::from(stop));
    }
    assert_eq!(compile(&[0, 0xfe, 0x60]), compile(&[0]));
    assert_eq!(
        compile(&[0x60, 0, 0xfe]),
        Err(CompileError::Decode(DecodeError::UnsupportedOpcode {
            opcode: 0xfe,
            offset: 2
        }))
    );
}

#[test]
fn long_push_programs_take_distant_overflow() {
    let full = full_stack();
    // Metered addresses follow from 76 bytes per push and a 36-byte normal publisher.
    for (pushes, stop, metered_jal) in [
        (46, false, 0x5850_006f),
        (46, true, 0x5890_006f),
        (47, false, 0x5d10_006f),
        (47, true, 0x5d50_006f),
    ] {
        let input = bytecode(&vec![2; pushes], stop);
        let candidate = compile(&input).unwrap();
        assert_layout(&candidate, pushes, stop);
        for index in 0..pushes {
            words::assert_push_body(candidate.machine_code(), 76 * index + 32, 2);
        }
        assert_eq!(
            u32::from_le_bytes(candidate.machine_code()[72..76].try_into().unwrap()),
            metered_jal
        );
        let normal = observe(&candidate, &[], pushes, None);
        assert_result(
            &normal,
            &vec![U256::from(2); pushes],
            false,
            17 * pushes as u64 + u64::from(stop),
        );
        let exceptional = observe(&candidate, &full, pushes, Some(0));
        assert_result(&exceptional, &full, true, 11);
    }
}

#[test]
fn push_from_one_below_capacity_before_next_push_fails() {
    let mut expected = full_stack();
    expected.pop();
    let initial = expected.clone();
    expected.push(U256::from(255));
    let input = [0x60, 255, 0x60, 1, 0];
    let candidate = compile(&input).unwrap();
    let actual = observe(&candidate, &initial, 2, Some(1));
    assert_result(&actual, &expected, true, 28);
}

#[test]
fn final_image_rejects_missing_misdirected_and_expanded_transfers() {
    let fragments = make_fragments(&[2], true);
    let publishers = publisher_inventory(&fragments);
    let source = emit(&fragments, &publishers);
    for (from, to, diagnostic) in [
        (
            "jal zero, push1_stack_overflow_exit",
            "jal zero, normal_exit",
            "targets",
        ),
        (
            "jal zero, push1_continue_0",
            "addi zero, zero, 0",
            "unexpected control transfer",
        ),
        (
            "jal zero, push1_continue_0",
            "jal zero, push1_overflow_0",
            "targets",
        ),
        (
            "jal zero, normal_exit",
            "jal zero, push1_stack_overflow_exit",
            "targets",
        ),
        (
            "bgeu s1, t0, push1_overflow_0",
            "bltu s1, t0, 8\n    jal zero, push1_overflow_0",
            "expected",
        ),
        (
            "push1_stack_overflow_exit",
            "other_label",
            "missing publisher label",
        ),
    ] {
        let modified = source.replace(from, to);
        let result = assemble_image(&modified).unwrap();
        let err = verified_program(&fragments, &publishers, modified, result).unwrap_err();
        assert!(
            matches!(&err, CompileError::Link { description } if description.contains(diagnostic)),
            "fixture {from:?}: {err:?}"
        );
    }
    let image = assemble_image(&source).unwrap();
    assert!(verified_program(&fragments[..1], &publishers, source, image).is_err());
    assert!(compose(&[stop_fragment(), generate_symbolic_push1(2, 2, 0)]).is_err());
}

#[test]
fn declarations_and_namespaces_reject_incomplete_or_corrupted_images() {
    let mut fragments = make_fragments(&[2], false);
    let publishers = publisher_inventory(&fragments);
    let source = emit(&fragments, &publishers);

    fragments[0].external_references.clear();
    let image = assemble_image(&source).unwrap();
    let missing = verified_program(&fragments, &publishers, source.clone(), image).unwrap_err();
    assert!(matches!(
        missing,
        CompileError::Link { description } if description.contains("unexpected control transfer")
    ));

    fragments = make_fragments(&[2], false);
    let external = fragments[0].external_references[0];
    fragments[0].external_references.push(external);
    let image = assemble_image(&source).unwrap();
    let duplicate = verified_program(&fragments, &publishers, source.clone(), image).unwrap_err();
    assert!(matches!(
        duplicate,
        CompileError::Link { description } if description.contains("duplicate symbolic transfer")
    ));

    fragments = make_fragments(&[2], false);
    fragments[0].external_references[0].role = PublisherRole::Normal;
    let image = assemble_image(&source).unwrap();
    let wrong_role = verified_program(&fragments, &publishers, source.clone(), image).unwrap_err();
    assert!(matches!(
        wrong_role,
        CompileError::Link { description } if description.contains("targets")
    ));

    for extra_transfer in [
        "    jal zero, normal_exit\n",
        "    beq zero, zero, normal_exit\n",
    ] {
        let expanded = source.replace(
            "push1_continue_0:\n",
            &format!("push1_continue_0:\n{extra_transfer}"),
        );
        let image = assemble_image(&expanded).unwrap();
        let error = verified_program(&make_fragments(&[2], false), &publishers, expanded, image)
            .unwrap_err();
        assert!(matches!(
            error,
            CompileError::Link { description } if description.contains("unexpected control transfer")
        ));
    }

    let corrupted = source.replace("jal zero, push1_continue_0", "jal zero, push1_overflow_0");
    let image = assemble_image(&corrupted).unwrap();
    let error =
        verified_program(&make_fragments(&[2], false), &publishers, corrupted, image).unwrap_err();
    assert!(matches!(
        error,
        CompileError::Link { description } if description.contains("targets")
    ));

    let collision = compose(&[
        generate_symbolic_push1(2, 2, 0),
        generate_symbolic_push1(3, 3, 0),
    ])
    .unwrap_err();
    assert!(matches!(
        collision,
        CompileError::Link { description } if description.contains("duplicate fragment entry")
    ));
    let local_collision = source.replace("push1_overflow_0", "normal_exit");
    assert!(assemble_image(&local_collision).is_err());

    let image = assemble_image(&source).unwrap();
    let missing_publisher = verified_program(
        &make_fragments(&[2], false),
        &[PublisherRole::Normal],
        source,
        image,
    )
    .unwrap_err();
    assert!(matches!(
        missing_publisher,
        CompileError::Link { description } if description.contains("missing Overflow publisher")
    ));
}

mod arithmetic;
mod gas;
mod pop_dup1;
mod push32;
mod words;

#[test]
fn pop_dup1_inventory_and_mixed_runtime() {
    for (input, roles) in [
        (
            &[0x50][..],
            vec![
                PublisherRole::Normal,
                PublisherRole::Underflow,
                PublisherRole::OutOfGas,
            ],
        ),
        (
            &[0x80][..],
            vec![
                PublisherRole::Normal,
                PublisherRole::Underflow,
                PublisherRole::Overflow,
                PublisherRole::OutOfGas,
            ],
        ),
        (
            &[0x60, 2, 0x50][..],
            vec![
                PublisherRole::Normal,
                PublisherRole::Underflow,
                PublisherRole::Overflow,
                PublisherRole::OutOfGas,
            ],
        ),
    ] {
        let instructions = decode_detailed(input).unwrap();
        let mut fragments = Vec::new();
        for (index, instruction) in instructions.iter().enumerate() {
            let continuation = if index + 1 < instructions.len() {
                match &instructions[index + 1] {
                    DecodedInstruction::Push { opcode: 0x60, .. } => {
                        format!("guest_push1_{}", index + 1)
                    }
                    DecodedInstruction::Pop { .. } => format!("guest_pop_{}", index + 1),
                    DecodedInstruction::Dup1 { .. } => format!("guest_dup1_{}", index + 1),
                    DecodedInstruction::Stop { .. } => "guest_stop".to_owned(),
                    _ => unreachable!(),
                }
            } else {
                PublisherRole::Normal.label().to_owned()
            };
            match instruction {
                DecodedInstruction::Push { value, .. } => {
                    let immediate = value.to::<u8>();
                    fragments.push(generate_symbolic_push1(immediate, immediate, index));
                }
                DecodedInstruction::Pop { .. } => {
                    fragments.push(generate_symbolic_pop(index, continuation))
                }
                DecodedInstruction::Dup1 { .. } => {
                    fragments.push(generate_symbolic_dup1(index, continuation))
                }
                DecodedInstruction::Stop { .. } => fragments.push(stop_fragment()),
                _ => unreachable!(),
            }
        }
        let candidate = compose(&fragments).unwrap();
        assert_eq!(publisher_inventory(&fragments), roles);
        let round_trip = assemble_image(candidate.assembly()).unwrap();
        assert_eq!(round_trip.bytes(), candidate.machine_code());
    }

    let pop = compose(&[generate_symbolic_pop(
        0,
        PublisherRole::Normal.label().to_owned(),
    )])
    .unwrap();
    let pop_result = pop_dup1::observe_guest(
        &pop,
        &[U256::from(2)],
        pop.termination_entry_pcs()[0],
        0,
        None,
        &[],
        2,
    );
    assert_result(&pop_result, &[], false, 10);

    let dup = compose(&[generate_symbolic_dup1(
        0,
        PublisherRole::Normal.label().to_owned(),
    )])
    .unwrap();
    let dup_result = pop_dup1::observe_guest(
        &dup,
        &[U256::from(2)],
        dup.termination_entry_pcs()[0],
        0,
        None,
        &[],
        3,
    );
    assert_result(&dup_result, &[U256::from(2), U256::from(2)], false, 21);

    let mixed = compose(&[
        generate_symbolic_dup1(0, "guest_pop_1".to_owned()),
        generate_symbolic_pop(1, PublisherRole::Normal.label().to_owned()),
    ])
    .unwrap();
    let mixed_result = pop_dup1::observe_guest(
        &mixed,
        &[U256::from(2)],
        mixed.termination_entry_pcs()[0],
        0,
        None,
        &[],
        5,
    );
    assert_result(&mixed_result, &[U256::from(2)], false, 31);
}

#[test]
fn declaration_verifier_rejects_misalignment_and_executable_bounds() {
    let bytes = 0x0080_006f_u32.to_le_bytes();
    let declaration = [DeclaredTransfer {
        site_pc: ENTRY_PC + 2,
        target_pc: ENTRY_PC + 4,
        kind: Transfer::Jal { rd: 0 },
    }];
    let error = verify_declared_transfers(&bytes, ENTRY_PC + 4, &declaration).unwrap_err();
    assert!(error.contains("not four-byte aligned"), "{error}");

    let error = verify_declared_transfers(
        &bytes,
        ENTRY_PC + 8,
        &[DeclaredTransfer {
            site_pc: ENTRY_PC,
            target_pc: ENTRY_PC + 4,
            kind: Transfer::Jal { rd: 0 },
        }],
    )
    .unwrap_err();
    assert!(error.contains("outside the executable image"), "{error}");
}

#[test]
#[ignore = "assembles multi-megabyte sources at the ABI image boundary"]
fn push1_capacity_boundary() {
    for (pushes, stop, size, accepted) in [
        (13_795, false, 1_048_536, true),
        (13_796, false, 1_048_612, false),
        (13_795, true, 1_048_540, true),
        (13_796, true, 1_048_616, false),
    ] {
        let fragments = make_fragments(&vec![2; pushes], stop);
        let publishers = publisher_inventory(&fragments);
        let source = emit(&fragments, &publishers);
        let image = assemble_image(&source).unwrap();
        assert_eq!(image.len(), size);
        assert_eq!(image.labels().len(), 4 * pushes + usize::from(stop) + 3);
        let source_bytes = source.len();
        let labels = image.labels().len();
        let result = verified_program(&fragments, &publishers, source, image);
        assert_eq!(
            compile_evm_bytecode(&bytecode(&vec![2; pushes], stop)),
            result
        );
        if accepted {
            let program = result.unwrap();
            assert_eq!(program.machine_code().len(), size);
            let target = ENTRY_PC + 76 * pushes as u64 + 4 * u64::from(stop) + 76;
            assert_eq!(program.termination_entry_pcs()[2], target);
            let observed = pop_dup1::observe_guest(
                &program,
                &[],
                target,
                3,
                Some((0, OOG_CHARGE_PATH)),
                &[],
                0,
            );
            assert_guest_result(&observed, &[], 3, 6);
        } else {
            assert_eq!(
                result,
                Err(CompileError::Layout(LayoutError::CodeOverlapsExitSlot {
                    code_end: ENTRY_PC + size as u64
                }))
            );
        }
        println!("pushes={pushes} stop={stop} source_bytes={source_bytes} labels={labels} asm=ok image_bytes={size} layout_accepted={accepted}");
    }
    // The first OOG JAL is at byte 20 and its publisher follows the
    // 76-byte normal/overflow tail prefix. One more PUSH exceeds J reach.
    for (stop, displacement) in [(false, 1_048_628), (true, 1_048_632)] {
        let fragments = make_fragments(&vec![2; 13_797], stop);
        let publishers = publisher_inventory(&fragments);
        let error = assemble_image(&emit(&fragments, &publishers)).unwrap_err();
        let diagnostic = format!(
            "BranchOutOfRange {{ label: \"out_of_gas_exit\", disp: {displacement}, max: 1048574"
        );
        assert!(error.to_string().contains(&diagnostic), "{error}");
        println!("pushes=13797 stop={stop} {error}");
    }
}

#[test]
fn capacity_check_preserves_unresolved_link_target() {
    let fragment = generate_symbolic_pop(0, "missing_successor".to_owned());
    let error = compose(&[fragment]).unwrap_err();
    assert!(
        matches!(error, CompileError::Link { ref description } if description.starts_with("RV64 assembly failed: UndefinedLabel { label: \"missing_successor\"")),
        "{error}"
    );
}

#[test]
fn capacity_check_preserves_decode_error() {
    let mut input = vec![0x01; 5_140];
    input.push(0xfe);
    assert_eq!(
        compile_evm_bytecode(&input),
        Err(CompileError::Decode(DecodeError::UnsupportedOpcode {
            offset: 5_140,
            opcode: 0xfe,
        }))
    );
}

#[test]
fn matching_pop_continuation_cannot_skip_the_next_fragment() {
    let fragments = [
        generate_symbolic_pop(0, "guest_stop".to_owned()),
        generate_symbolic_pop(1, "guest_stop".to_owned()),
        stop_fragment(),
    ];
    let error = compose(&fragments).unwrap_err();
    assert!(
        matches!(error, CompileError::Link { ref description } if description.contains("targets 0x80000060, expected 0x80000030")),
        "{error}"
    );
}

#[test]
fn matching_push1_continuation_cannot_skip_the_next_fragment() {
    let mut fragments = make_fragments(&[1, 2, 3], false);
    let original = "jal zero, push1_continue_0";
    assert_eq!(fragments[0].source.matches(original).count(), 1);
    fragments[0].source = fragments[0]
        .source
        .replace(original, "jal zero, guest_push1_2");
    let mut continuations = fragments[0]
        .local_transfers
        .iter_mut()
        .filter(|declaration| declaration.site_word == 17);
    continuations.next().unwrap().target_symbol = "guest_push1_2".to_owned();
    assert!(continuations.next().is_none());

    let publishers = publisher_inventory(&fragments);
    assert_eq!(
        publishers,
        [
            PublisherRole::Normal,
            PublisherRole::Overflow,
            PublisherRole::OutOfGas
        ]
    );
    let source = emit(&fragments, &publishers);
    let image = assemble_image(&source).expect("mutated source must assemble");
    let publisher_pcs: Vec<_> = publishers
        .iter()
        .map(|role| image.label_address(role.label()).unwrap())
        .collect();
    let normal_pc = publisher_pcs[0];
    let mut fragment_end = normal_pc;
    let mut declarations = Vec::new();
    for fragment in fragments.iter().rev() {
        let entry_pc = image.label_address(&fragment.entry_symbol).unwrap();
        for declaration in &fragment.local_transfers {
            declarations.push(DeclaredTransfer {
                site_pc: transfer_site_pc(entry_pc, fragment_end, declaration.site_word).unwrap(),
                target_pc: image.label_address(&declaration.target_symbol).unwrap(),
                kind: declaration.kind,
            });
        }
        for declaration in &fragment.external_references {
            declarations.push(DeclaredTransfer {
                site_pc: transfer_site_pc(entry_pc, fragment_end, declaration.site_word).unwrap(),
                target_pc: image.label_address(declaration.role.label()).unwrap(),
                kind: declaration.kind,
            });
        }
        fragment_end = entry_pc;
    }

    verify_declared_transfers(image.bytes(), normal_pc, &declarations)
        .expect("encoded transfers must agree with their declarations");
    let error = verify_final_image(
        image.bytes(),
        fragments.iter().map(|fragment| fragment.fixed_layout),
        PublisherLayout::SymbolicNormalOverflowOutOfGas,
        &publisher_pcs,
    )
    .unwrap_err();
    assert!(error.contains("targets"), "{error}");
    assert!(error.contains("0x80000098"), "{error}");
    assert!(error.contains("0x8000004c"), "{error}");
}

#[test]
fn declaration_site_must_belong_to_its_fragment() {
    let mut fragments = make_fragments(&[2, 3], false);
    let mut stolen = fragments[1].external_references.remove(0);
    stolen.site_word += 19;
    fragments[0].external_references.push(stolen);
    let error = compose(&fragments).unwrap_err();
    assert!(
        matches!(error, CompileError::Link { description } if description.contains("outside its owning fragment"))
    );
}

#[test]
fn normal_publisher_writes_remaining_before_status() {
    let program = compile_evm_bytecode(&[0]).unwrap();
    let entry = program.termination_entry_pcs()[0];
    for limit in [7, 0] {
        let mut executor = RvemuExecutor::new().unwrap();
        executor.load_code(program.machine_code()).unwrap();
        executor
            .write_memory(program.exit_pc(), &0x0010_0073_u32.to_le_bytes())
            .unwrap();
        initialize_guest_state(&mut executor, limit).unwrap();
        executor.execute(ENTRY_PC, entry, 1).unwrap();
        let mut initial = [0; 48];
        executor
            .read_memory(METADATA_REGION.start(), &mut initial)
            .unwrap();
        let record = |status, published| {
            GuestMetadata::new(status, 0, EVM_STACK_REGION.start(), limit, limit, published)
                .encode()
        };
        assert_eq!(initial, record(GuestExecutionStatus::Running, 0));
        executor
            .write_memory(METADATA_REGION.start() + 40, &u64::MAX.to_le_bytes())
            .unwrap();
        let (exit, trace) = observe_publication(
            &mut executor,
            &program,
            entry,
            program.normal_termination_instructions(),
        );
        assert_eq!(trace[0], record(GuestExecutionStatus::Running, u64::MAX));
        assert_eq!(
            &trace[0..5],
            &[record(GuestExecutionStatus::Running, u64::MAX); 5]
        );
        assert_eq!(
            &trace[5..8],
            &[record(GuestExecutionStatus::Running, limit); 3]
        );
        assert_eq!(
            trace[trace.len() - 2],
            record(GuestExecutionStatus::Normal, limit)
        );
        assert_eq!(exit.exit_pc, program.exit_pc());
        let guest = read_guest_result(&mut executor, &exit, limit).unwrap();
        assert_eq!(guest.remaining_gas(), limit);
    }
}

const FUNDED_CHARGE_PATH: &[(u64, u32)] = &[
    (0, 0x13),
    (4, 0x13),
    (8, 0x03),
    (12, 0x13),
    (16, 0x63),
    (24, 0x33),
    (28, 0x23),
];

const OOG_CHARGE_PATH: &[(u64, u32)] = &[
    (0, 0x13),
    (4, 0x13),
    (8, 0x03),
    (12, 0x13),
    (16, 0x63),
    (20, 0x6f),
];

#[test]
fn metered_push_failure_preserves_allocation_and_settles_residual_gas() {
    use GuestExecutionStatus::{GuestException, Running};
    let full = full_stack();
    let initial = &full[..full.len() - 1];
    let mut expected = initial.to_vec();
    expected.push(U256::from(255));
    let program = compile(&[0x60, 255, 0x60, 1, 0]).unwrap();
    let publishers = program.termination_entry_pcs();
    for (limit, code, publisher, residual, path) in [
        (5, 3, publishers[2], 2, OOG_CHARGE_PATH),
        (11, 1, publishers[1], 5, METERED_OVERFLOW),
    ] {
        let observed = pop_dup1::observe_guest(
            &program,
            initial,
            publisher,
            code,
            Some((76, path)),
            &[],
            limit,
        );
        let full_s1 = EVM_STACK_REGION.end();
        let record = |status, code, pointer, live| {
            GuestMetadata::new(status, code, pointer, limit, live, 0).encode()
        };
        assert_eq!(observed.body.executed_instructions, 17 + path.len() as u64);
        assert_eq!(observed.guest.status(), GuestException);
        assert_eq!(observed.guest.exception_code(), code);
        assert_eq!(observed.guest.stack(), expected);
        assert_eq!(observed.guest.final_s1(), full_s1);
        assert_eq!(observed.guest.remaining_gas(), 0);
        assert_eq!(observed.guest.gas_used(), limit);
        assert_eq!(
            observed.trace[0],
            record(Running, 0, EVM_STACK_REGION.start(), residual)
        );
        assert_eq!(observed.trace[5], record(Running, code, full_s1, residual));
        assert_eq!(observed.trace[6..9], [record(Running, code, full_s1, 0); 3]);
        assert_eq!(
            observed.trace[9..],
            [record(GuestException, code, full_s1, 0); 2]
        );
    }
}

#[test]
fn first_push_reaches_oog_beyond_conditional_branch_range() {
    let program = compile(&bytecode(&[2; 55], false)).unwrap();
    let target = program.termination_entry_pcs()[2];
    assert_eq!(target, ENTRY_PC + 55 * 76 + 76);
    assert!(target - (ENTRY_PC + 16) > 4094);
    let observed =
        pop_dup1::observe_guest(&program, &[], target, 3, Some((0, OOG_CHARGE_PATH)), &[], 0);
    assert_guest_result(&observed, &[], 3, 6);
}

#[test]
fn final_image_rejects_diverted_oog_even_when_declaration_agrees() {
    let mut fragments = make_fragments(&[2], false);
    let publishers = publisher_inventory(&fragments);
    let source = emit(&fragments, &publishers).replace(
        "jal zero, out_of_gas_exit",
        "jal zero, push1_stack_overflow_exit",
    );
    let image = assemble_image(&source).unwrap();
    let error = verified_program(&fragments, &publishers, source.clone(), image).unwrap_err();
    assert!(error.to_string().contains("targets"));

    let declaration = fragments[0]
        .external_references
        .iter_mut()
        .find(|declaration| declaration.role == PublisherRole::OutOfGas)
        .unwrap();
    declaration.role = PublisherRole::Overflow;
    let image = assemble_image(&source).unwrap();
    let error = verified_program(&fragments, &publishers, source, image).unwrap_err();
    assert!(error
        .to_string()
        .contains("targets 0x80000070, expected 0x80000098"));
}

#[test]
fn final_image_rejects_corrupted_charge_and_oog_publication() {
    let fragments = make_fragments(&[2], false);
    let publishers = publisher_inventory(&fragments);
    let source = emit(&fragments, &publishers);
    let (body, oog) = source.split_once("out_of_gas_exit:\n").unwrap();
    for (mutated, diagnostic) in
        [
            (
                source.replace("bgeu t0, t2", "bge t0, t2"),
                "expected Branch",
            ),
            (
                source.replace("jal zero, out_of_gas_exit", "addi zero, zero, 0"),
                "unexpected control transfer",
            ),
            (
                source.replace("sub t0, t0, t2", "add t0, t0, t2"),
                "expected 0x407282b3",
            ),
            (
                source.replace("sd t0, 32(t1)", "addi zero, zero, 0"),
                "expected 0x02533023",
            ),
            (
                format!(
                    "{body}out_of_gas_exit:\n{}",
                    oog.replace("sd zero, 40(t1)", "addi zero, zero, 0")
                ),
                "OutOfGas publisher",
            ),
            (
                format!("{body}out_of_gas_exit:\n{}", oog.replace(
                "sd zero, 32(t1)\n    sd zero, 40(t1)\n    addi t0, zero, 2\n    sd t0, 0(t1)",
                "addi t0, zero, 2\n    sd t0, 0(t1)\n    sd zero, 32(t1)\n    sd zero, 40(t1)"
            )),
                "OutOfGas publisher",
            ),
        ]
    {
        assert_ne!(mutated, source);
        let image = assemble_image(&mutated).unwrap();
        let error = verified_program(&fragments, &publishers, mutated, image).unwrap_err();
        assert!(error.to_string().contains(diagnostic), "{error}");
    }
}

mod verifier_data_path {
    use super::*;

    const NOP: u32 = 0x0000_0013;
    const STACK_ADVANCE: u32 = 0x0204_8493;

    fn verify_witness(
        bytecode: &[u8],
        fragment: usize,
        word: usize,
        from: (&str, u32),
        to: (&str, u32),
    ) -> Result<CompiledRv64Program, CompileError> {
        let mut fragments = lower(bytecode).unwrap();
        let control = compose(&fragments).expect("unmodified image must verify");
        let publishers = publisher_inventory(&fragments);
        let mut expected = control.machine_code().to_vec();
        let offset = word * RV64_INSTRUCTION_SIZE as usize;
        assert_eq!(expected[offset..offset + 4], from.1.to_le_bytes());
        expected[offset..offset + 4].copy_from_slice(&to.1.to_le_bytes());
        let source = &mut fragments[fragment].source;
        assert_eq!(source.matches(from.0).count(), 1);
        *source = source.replacen(from.0, to.0, 1);
        let source = emit(&fragments, &publishers);
        let image = assemble_image(&source).unwrap();
        assert_eq!(image.bytes(), expected, "only the witness word may change");
        verified_program(&fragments, &publishers, source, image)
    }

    fn rejects_witness(
        bytecode: &[u8],
        fragment: usize,
        word: usize,
        from: (&str, u32),
        to: (&str, u32),
    ) {
        let error = verify_witness(bytecode, fragment, word, from, to)
            .expect_err("production verifier accepted the corrupted image");
        let pc = ENTRY_PC + word as u64 * RV64_INSTRUCTION_SIZE;
        let diagnostic = format!(
            "RV64 final-image verification failed: at {pc:#x}: word {:#010x}, expected {:#010x}",
            to.1, from.1
        );
        assert!(
            matches!(&error, CompileError::Link { description } if description == &diagnostic),
            "{error:?}"
        );
    }

    #[test]
    fn rejects_wrong_push1_immediate() {
        rejects_witness(
            &[0x60, 7],
            0,
            11,
            ("addi t0, zero, 7", 0x0070_0293),
            ("addi t0, zero, 6", 0x0060_0293),
        );
    }

    #[test]
    fn rejects_wrong_dup1_source_limb() {
        rejects_witness(
            &[0x60, 7, 0x80],
            1,
            31,
            ("ld t1, -32(s1)", 0xfe04_b303),
            ("ld t1, -24(s1)", 0xfe84_b303),
        );
    }

    #[test]
    fn rejects_missing_push1_stack_advance() {
        rejects_witness(
            &[0x60, 7, 0x60, 8],
            0,
            16,
            ("addi s1, s1, 32", STACK_ADVANCE),
            ("addi zero, zero, 0", NOP),
        );
    }

    #[test]
    fn rejects_missing_dup1_stack_advance() {
        rejects_witness(
            &[0x60, 7, 0x80],
            1,
            39,
            ("addi s1, s1, 32", STACK_ADVANCE),
            ("addi zero, zero, 0", NOP),
        );
    }

    #[test]
    fn rejects_nonzero_truncated_push1_immediate() {
        rejects_witness(
            &[0x60, 0xff, 0x60],
            1,
            30,
            ("addi t0, zero, 0", 0x0000_0293),
            ("addi t0, zero, 1", 0x0010_0293),
        );
    }

    #[test]
    fn rejects_equivalent_noncanonical_capacity_adds() {
        // Both operand orders compute the same capacity limit in RV64.
        for (fragment, word) in [(0, 9), (1, 29)] {
            rejects_witness(
                &[0x60, 7, 0x80],
                fragment,
                word,
                ("add t0, s0, t0", 0x0054_02b3),
                ("add t0, t0, s0", 0x0082_82b3),
            );
        }
    }
}

mod mstore;

mod evm_return;
mod word;

fn p1_bind_forged_frontend(
    bytecode: &[u8],
    instructions: &[DecodedInstruction],
) -> Result<CompiledRv64Program, CompileError> {
    let fragments = lower_decoded(bytecode, instructions);
    let ComposedImage {
        publishers,
        assembly,
        image,
        ..
    } = compose_image(&fragments).unwrap();
    bind_program_for_bytecode(&fragments, &publishers, assembly, image, bytecode)
}

#[test]
fn p1_w3_rejects_coherent_frontend_misdecoding() {
    let push = DecodedInstruction::Push {
        value: U256::from(5),
        opcode: 0x60,
        offset: 0,
    };
    let mut failures = Vec::new();
    for (bytecode, instructions) in [
        (&[0x03][..], &[DecodedInstruction::Add { offset: 0 }][..]),
        (&[0x60, 5, 0x50][..], &[push][..]),
        (&[0x60, 5, 0x00][..], &[push][..]),
    ] {
        match p1_bind_forged_frontend(bytecode, instructions) {
            Err(CompileError::Link { description }) => println!("{bytecode:02x?}: {description}"),
            Ok(program) => failures.push(format!(
                "{bytecode:02x?}: accepted {} image bytes",
                program.machine_code().len()
            )),
            Err(error) => failures.push(format!("{bytecode:02x?}: unexpected {error:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn p1_w4_rejects_push_immediate_as_instruction() {
    let bytecode = [0x61, 0x01, 0x50];
    let instructions = [
        DecodedInstruction::Push {
            value: U256::ONE,
            opcode: 0x60,
            offset: 0,
        },
        DecodedInstruction::Pop { offset: 2 },
    ];
    match p1_bind_forged_frontend(&bytecode, &instructions) {
        Err(CompileError::Link { description }) => println!("{description}"),
        Ok(program) => panic!("accepted {} image bytes", program.machine_code().len()),
        Err(error) => panic!("unexpected {error:?}"),
    }
}

#[test]
fn p1_production_error_precedence() {
    let mut oversized = vec![0x52; 1969];
    oversized.extend([0x60, 0].repeat(4));
    oversized.extend([0x50; 12]);
    oversized.push(0);
    assert_eq!(
        compile_evm_bytecode(&oversized),
        Err(CompileError::Layout(LayoutError::CodeOverlapsExitSlot {
            code_end: ENTRY_PC + 262_144 * RV64_INSTRUCTION_SIZE,
        }))
    );
    // Replace the STOP, making the unsupported byte reachable.
    *oversized.last_mut().unwrap() = 0xfe;
    assert_eq!(
        compile_evm_bytecode(&oversized),
        Err(CompileError::Decode(DecodeError::UnsupportedOpcode {
            offset: oversized.len() - 1,
            opcode: 0xfe,
        }))
    );

    let mut fragment = stop_fragment();
    fragment.source = fragment
        .source
        .replace("guest_stop:\n", "guest_stop:\n    li t0, 0x12345\n");
    let fragments = [fragment];
    let composed = compose_image(&fragments).unwrap();
    assert_eq!(composed.projected_len, 44);
    assert_eq!(composed.image.len(), 48);
    assert_eq!(
        compose_verified_for_bytecode(&fragments, &[0x00]),
        Err(verification_error(
            "unexpected control transfer 0x0040006f at 0x80000008".to_owned()
        ))
    );
}

#[test]
fn p1_l1_rejects_push_immediate_forgery_with_identical_publisher_inventory() {
    let push1_one = DecodedInstruction::Push {
        value: U256::ONE,
        opcode: 0x60,
        offset: 0,
    };
    let cases = [
        (
            &[0x61, 0x01, 0x5f][..],
            [
                push1_one,
                DecodedInstruction::Push {
                    value: U256::ZERO,
                    opcode: 0x5f,
                    offset: 2,
                },
            ],
        ),
        (
            &[0x61, 0x01, 0x5a][..],
            [push1_one, DecodedInstruction::Gas { offset: 2 }],
        ),
    ];
    for (bytecode, forged_instructions) in cases {
        let canonical_fragments = lower(bytecode).unwrap();
        let canonical = compose_image(&canonical_fragments).unwrap();
        let forged_fragments = lower_decoded(bytecode, &forged_instructions);
        let forged = compose_image(&forged_fragments).unwrap();
        assert_eq!(
            forged.publishers, canonical.publishers,
            "forged fixture for {bytecode:02x?} must share the canonical publisher inventory"
        );
        match bind_program_for_bytecode(
            &forged_fragments,
            &forged.publishers,
            forged.assembly,
            forged.image,
            bytecode,
        ) {
            Err(CompileError::Link { description }) => {
                assert!(
                    !description.contains("incorrect publisher count"),
                    "{bytecode:02x?}: expected rejection past publisher-count check, got: {description}"
                );
            }
            Ok(program) => panic!(
                "{bytecode:02x?}: accepted {} image bytes",
                program.machine_code().len()
            ),
            Err(error) => panic!("{bytecode:02x?}: unexpected {error:?}"),
        }
    }
}

#[test]
fn p1_l1_rejects_post_terminal_instruction_forgery() {
    let push5 = DecodedInstruction::Push {
        value: U256::from(5),
        opcode: 0x60,
        offset: 0,
    };
    let cases: [(&[u8], &[DecodedInstruction], bool); 6] = [
        (
            &[0x00, 0x01],
            &[
                DecodedInstruction::Stop { offset: 0 },
                DecodedInstruction::Add { offset: 1 },
            ],
            false,
        ),
        (
            &[0x00, 0x01],
            &[DecodedInstruction::Add { offset: 1 }],
            false,
        ),
        (
            &[0x60, 5, 0x00, 0x5f],
            &[
                push5,
                DecodedInstruction::Stop { offset: 2 },
                DecodedInstruction::Push {
                    value: U256::ZERO,
                    opcode: 0x5f,
                    offset: 3,
                },
            ],
            true,
        ),
        (
            &[0x60, 5, 0xf3, 0x01],
            &[
                push5,
                DecodedInstruction::Return { offset: 2 },
                DecodedInstruction::Add { offset: 3 },
            ],
            false,
        ),
        (
            &[0x60, 5, 0xf3, 0x01],
            &[push5, DecodedInstruction::Add { offset: 3 }],
            false,
        ),
        (
            &[0x60, 5, 0xf3, 0x50],
            &[
                push5,
                DecodedInstruction::Return { offset: 2 },
                DecodedInstruction::Pop { offset: 3 },
            ],
            true,
        ),
    ];
    for (bytecode, forged_instructions, same_inventory) in cases {
        let canonical = compose_image(&lower(bytecode).unwrap()).unwrap();
        let forged_fragments = lower_decoded(bytecode, forged_instructions);
        let forged = compose_image(&forged_fragments).unwrap();
        if same_inventory {
            assert_eq!(
                forged.publishers, canonical.publishers,
                "forged fixture for {bytecode:02x?} must share the canonical publisher inventory"
            );
        }
        match bind_program_for_bytecode(
            &forged_fragments,
            &forged.publishers,
            forged.assembly,
            forged.image,
            bytecode,
        ) {
            Err(CompileError::Link { description }) => {
                if same_inventory {
                    assert!(
                        !description.contains("incorrect publisher count"),
                        "{bytecode:02x?}: expected rejection past publisher-count check, got: {description}"
                    );
                }
            }
            Ok(program) => panic!(
                "{bytecode:02x?}: accepted {} image bytes",
                program.machine_code().len()
            ),
            Err(error) => panic!("{bytecode:02x?}: unexpected {error:?}"),
        }
    }
}

#[test]
fn p1_l1_rejects_truncated_push_alignment_forgery() {
    let cases = [
        (
            &[0x60][..],
            DecodedInstruction::Push {
                value: U256::ONE,
                opcode: 0x60,
                offset: 0,
            },
            "at 0x8000002c",
        ),
        (
            &[0x61, 0x01][..],
            DecodedInstruction::Push {
                value: U256::ONE,
                opcode: 0x61,
                offset: 0,
            },
            "incorrect PUSH2 value",
        ),
        (
            &[0x7f, 0x01][..],
            DecodedInstruction::Push {
                value: U256::ONE,
                opcode: 0x7f,
                offset: 0,
            },
            "incorrect PUSH32 value",
        ),
    ];
    for (bytecode, forged_instruction, expected_fragment) in cases {
        match p1_bind_forged_frontend(bytecode, &[forged_instruction]) {
            Err(CompileError::Link { description }) => {
                assert!(
                    description.contains(expected_fragment),
                    "{bytecode:02x?}: expected error containing {expected_fragment:?}, got: {description}"
                );
            }
            Ok(program) => panic!(
                "{bytecode:02x?}: accepted {} image bytes",
                program.machine_code().len()
            ),
            Err(error) => panic!("{bytecode:02x?}: unexpected {error:?}"),
        }
    }
}
