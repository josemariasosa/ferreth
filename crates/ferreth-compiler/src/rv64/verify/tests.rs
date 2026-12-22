use super::*;
use crate::compiler::compile_evm_bytecode;
use asm_rs::{assemble, Arch};

const NOP: u32 = 0x0000_0013;
const MIXED_INPUT: &[u8] = &[0x60, 7, 0x80, 0x50, 0x01, 0x03, 0x00];

#[test]
fn indexed_dup_verifier_checks_source_and_all_machine_words() {
    for depth in 1..=16u8 {
        let opcode = depth + 0x7f;
        let code = [opcode];
        let decoded = crate::decode_detailed(&code).unwrap();
        let expected = Fragment::from_decoded(&decoded[0], &code).unwrap();
        let program = compile_evm_bytecode(&code).unwrap();
        let canonical = program.machine_code();
        let entries = program.termination_entry_pcs();
        let verify = |bytes: Vec<u8>, fragment| {
            VerifiedImage::new(bytes, [fragment].into_iter(), entries.to_vec())
        };
        verify(canonical.to_vec(), expected).unwrap();
        verify_physical_pc_graph(canonical).unwrap();
        assert_eq!(
            entries[0],
            ENTRY_PC + if depth == 1 { 24 * 4 } else { 25 * 4 }
        );
        assert_eq!(entries.len(), 4);
        for (index, word) in canonical.as_chunks::<4>().0.iter().enumerate() {
            let original = u32::from_le_bytes(*word);
            for replacement in [NOP, original ^ (1 << 20)] {
                if original == replacement {
                    continue;
                }
                let mut bytes = canonical.to_vec();
                replace_word(&mut bytes, index * 4, replacement);
                assert!(verify(bytes, expected).is_err(), "DUP{depth} word {index}");
            }
        }
        // A valid neighboring depth with the same physical layout is still
        // semantically incompatible with the original source instruction.
        if depth > 1 {
            let other = if depth == 16 { 15 } else { depth + 1 };
            let neighbor = compile_evm_bytecode(&[other + 0x7f]).unwrap();
            assert_eq!(neighbor.termination_entry_pcs(), entries);
            assert!(verify(neighbor.machine_code().to_vec(), expected).is_err());
            assert!(Fragment::from_decoded(
                &DecodedInstruction::Dup {
                    index: other,
                    offset: 0
                },
                &code
            )
            .is_err());
        }
        for invalid in [0, 17, 255] {
            assert!(verify(canonical.to_vec(), Fragment::MeteredDup(invalid)).is_err());
        }
    }
    assert!(Fragment::from_decoded(&DecodedInstruction::Dup1 { offset: 0 }, &[0x81]).is_err());
    assert!(Fragment::from_decoded(
        &DecodedInstruction::Dup {
            index: 2,
            offset: 0
        },
        &[0x90]
    )
    .is_err());
}

#[test]
fn verified_binding_rejects_altered_image_or_publisher_entries() {
    let compiled = compile_evm_bytecode(MIXED_INPUT).unwrap();
    let fragments = [
        Fragment::MeteredPush1(7),
        Fragment::MeteredDup(1),
        Fragment::MeteredPop,
        Fragment::MeteredArithmetic(ArithmeticCore::Add),
        Fragment::MeteredArithmetic(ArithmeticCore::Sub),
        Fragment::Stop,
    ];
    let bytes = compiled.machine_code().to_vec();
    let entries = compiled.termination_entry_pcs().to_vec();
    let verify = |bytes, entries| VerifiedImage::new(bytes, fragments.into_iter(), entries);
    assert!(verify(bytes.clone(), entries.clone()).is_ok());

    let mut shifted = entries.clone();
    shifted[0] += 4;
    assert!(verify(bytes.clone(), shifted).is_err());

    let mut altered = bytes.clone();
    altered
        .last_chunk_mut::<4>()
        .unwrap()
        .copy_from_slice(&NOP.to_le_bytes());
    assert!(verify(altered, entries.clone()).is_err());

    // A valid image and publisher list for a different fragment sequence
    // still cannot obtain a verified binding for these fragments.
    let stop = compile_evm_bytecode(&[0]).unwrap();
    assert!(verify(
        stop.machine_code().to_vec(),
        stop.termination_entry_pcs().to_vec(),
    )
    .is_err());
}

#[test]
fn verified_binding_derives_publisher_roles_instead_of_trusting_a_coherent_extra_inventory() {
    let stop = compile_evm_bytecode(&[0]).unwrap();
    let mixed = compile_evm_bytecode(MIXED_INPUT).unwrap();
    let mixed_publisher = |index| {
        let pc: u64 = mixed.termination_entry_pcs()[index];
        (pc - ENTRY_PC) as usize
    };
    let mut bytes = stop.machine_code().to_vec();
    let underflow = ENTRY_PC + bytes.len() as u64;
    bytes.extend_from_slice(&mixed.machine_code()[mixed_publisher(1)..mixed_publisher(2)]);
    let oog = ENTRY_PC + bytes.len() as u64;
    bytes.extend_from_slice(&mixed.machine_code()[mixed_publisher(3)..]);
    let publisher_pcs = vec![stop.termination_entry_pcs()[0], underflow, oog];

    // These words agree with the supplied roles and PCs, but STOP needs
    // neither of these appended publishers.
    verify_final_image(
        &bytes,
        [Fragment::Stop],
        PublisherLayout::SymbolicNormalUnderflowOutOfGas,
        &publisher_pcs,
    )
    .unwrap();
    let error = VerifiedImage::new(bytes, [Fragment::Stop].into_iter(), publisher_pcs).unwrap_err();
    assert_eq!(error, "incorrect publisher count for guest layout");
}

fn check_words(words: &[u32], sites: &[Site]) -> Result<(), String> {
    let bytes = words
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .collect::<Vec<_>>();
    Image {
        bytes: &bytes,
        base_pc: ENTRY_PC,
    }
    .verify_block(ENTRY_PC, words.len() as u64, sites)
}

#[test]
fn decodes_signed_jal_literals() {
    for (word, rd, displacement) in [
        (0x0080_006f, 0, 8),
        (0xffdf_f06f, 0, -4),
        (0x0090_006f, 0, 2056),
        (0x8000_006f, 0, -1_048_576),
        (0x7fff_f06f, 0, 1_048_574),
        (0x7fdf_f06f, 0, 1_048_572),
        (0x0080_00ef, 1, 8),
    ] {
        assert_eq!(
            decode_transfer(ENTRY_PC, word),
            Ok((Transfer::Jal { rd }, displacement))
        );
    }
    check_words(&[NOP, 0xffdf_f06f], &[Site::jal(1, 0, ENTRY_PC)]).unwrap();
}

#[test]
fn decodes_signed_branch_literals() {
    for (word, funct3, rs1, rs2, displacement) in [
        (0x0062_8463, 0, 5, 6, 8),
        (0xfe62_8ee3, 0, 5, 6, -4),
        (0x0062_80e3, 0, 5, 6, 2048),
        (0x8000_0063, 0, 0, 0, -4096),
        (0x7e00_0fe3, 0, 0, 0, 4094),
    ] {
        assert_eq!(
            decode_transfer(ENTRY_PC, word),
            Ok((Transfer::Branch { funct3, rs1, rs2 }, displacement))
        );
    }
    check_words(&[NOP, 0xfe62_8ee3], &[Site::branch(1, 0, 5, 6, ENTRY_PC)]).unwrap();
}

#[test]
fn rejects_wrong_jal_target_register_and_opcode() {
    let sites = [Site::jal(0, 0, ENTRY_PC + 8)];
    check_words(&[0x0080_006f, NOP, NOP, NOP], &sites).unwrap();
    for (word, diagnostic) in [
        (0x00c0_006f, "targets 0x8000000c, expected 0x80000008"),
        (0x0080_00ef, "Jal { rd: 1 }, expected Jal { rd: 0 }"),
        (NOP, "unexpected opcode 0x13"),
        (0x0062_8463, "expected Jal { rd: 0 }"),
    ] {
        let error = check_words(&[word, NOP, NOP, NOP], &sites).unwrap_err();
        assert!(error.contains(diagnostic), "{error}");
    }
}

#[test]
fn rejects_lf027_missing_jal_sign_bit() {
    let sites = [Site::jal(1, 0, ENTRY_PC)];
    let correct = 0xffdf_f06f;
    check_words(&[NOP, correct], &sites).unwrap();
    let error = check_words(&[NOP, correct ^ 0x8000_0000], &sites).unwrap_err();
    assert!(
        error.contains("full word at PC 0x80100000 is outside"),
        "{error}"
    );
}

#[test]
fn rejects_wrong_branch_condition_operands_and_target() {
    let sites = [Site::branch(0, 0, 5, 6, ENTRY_PC + 8)];
    check_words(&[0x0062_8463, NOP, NOP, NOP], &sites).unwrap();
    for (word, diagnostic) in [
        (0x0062_9463, "funct3: 1, rs1: 5, rs2: 6"),
        (0x0063_0463, "funct3: 0, rs1: 6, rs2: 6"),
        (0x0052_8463, "funct3: 0, rs1: 5, rs2: 5"),
        (0x0062_8663, "targets 0x8000000c, expected 0x80000008"),
    ] {
        let error = check_words(&[word, NOP, NOP, NOP], &sites).unwrap_err();
        assert!(error.contains(diagnostic), "{error}");
    }
}

#[test]
fn rejects_assembler_accepted_halfword_target() {
    let bytes = assemble(
        "jal zero, 6\naddi zero, zero, 0\naddi zero, zero, 0",
        Arch::Rv64,
    )
    .unwrap();
    let image = Image {
        bytes: &bytes,
        base_pc: ENTRY_PC,
    };
    assert_eq!(image.word(ENTRY_PC), Ok(0x0060_006f));
    let error = image
        .verify_block(ENTRY_PC, 3, &[Site::jal(0, 0, ENTRY_PC + 6)])
        .unwrap_err();
    assert!(
        error.contains("PC 0x80000006 is not four-byte aligned"),
        "{error}"
    );
}

#[test]
fn checks_full_word_site_and_target_bounds() {
    let words = [0x0080_006f, NOP, NOP].map(u32::to_le_bytes);
    let bytes = words.as_flattened();
    let sites = [Site::jal(0, 0, ENTRY_PC + 8)];
    for (len, start, diagnostic) in [
        (3, ENTRY_PC, "full word at PC 0x80000000 is outside"),
        (8, ENTRY_PC, "full word at PC 0x80000008 is outside"),
        (11, ENTRY_PC, "full word at PC 0x80000008 is outside"),
        (12, ENTRY_PC + 2, "PC 0x80000002 is not four-byte aligned"),
        (12, ENTRY_PC + 1, "PC 0x80000001 is not four-byte aligned"),
        (12, ENTRY_PC - 4, "full word at PC 0x7ffffffc is outside"),
    ] {
        let image = Image {
            bytes: &bytes[..len],
            base_pc: ENTRY_PC,
        };
        let error = image.verify_block(start, 1, &sites).unwrap_err();
        assert!(error.contains(diagnostic), "{error}");
    }
    check_words(&[0x0080_006f, NOP, NOP], &sites).unwrap();
    let error = check_words(&[0xffdf_f06f], &[Site::jal(0, 0, ENTRY_PC - 4)]).unwrap_err();
    assert!(
        error.contains("full word at PC 0x7ffffffc is outside"),
        "{error}"
    );
}

#[test]
fn rejects_pc_arithmetic_wraparound() {
    for (site, word) in [(0, 0xffdf_f06f_u32), (u64::MAX - 3, 0x0080_006f)] {
        let image = Image {
            bytes: &word.to_le_bytes(),
            base_pc: site,
        };
        let error = image
            .verify_block(site, 1, &[Site::jal(0, 0, site)])
            .unwrap_err();
        assert!(error.contains("target address overflow"), "{error}");
    }
    assert!(pc_at_word(u64::MAX - 3, 1).is_err());
    assert!(pc_at_word(0, u64::MAX).is_err());
}

#[test]
fn rejects_missing_duplicate_and_inconsistent_site_declarations() {
    let words = [0x0080_006f, NOP, NOP];
    let continuation = ENTRY_PC + 8;
    let missing = check_words(&words, &[]).unwrap_err();
    assert!(missing.contains("unexpected control transfer"), "{missing}");
    for sites in [
        vec![Site::jal(0, 0, continuation), Site::jal(0, 0, continuation)],
        vec![Site::jal(0, 0, continuation), Site::jal(3, 0, continuation)],
        vec![Site::jal(2, 0, continuation), Site::jal(0, 0, continuation)],
    ] {
        let error = check_words(&words, &sites).unwrap_err();
        assert!(
            error.contains("invalid or duplicated site declaration"),
            "{error}"
        );
    }
}

#[test]
fn rejects_unexpected_assembler_branch_expansion() {
    let padding = "addi zero, zero, 0\n".repeat(1249);
    let source = format!("beq t0, t1, destination\n{padding}destination:\naddi zero, zero, 0\n");
    let bytes = assemble(&source, Arch::Rv64).unwrap();
    let image = Image {
        bytes: &bytes,
        base_pc: ENTRY_PC,
    };
    assert_eq!(image.word(ENTRY_PC), Ok(0x0062_9463)); // BNE +8
    assert_eq!(image.word(ENTRY_PC + 4), Ok(0x3880_106f)); // JAL +5000
    let error = image
        .verify_block(ENTRY_PC, 3, &[Site::branch(0, 0, 5, 6, ENTRY_PC + 5080)])
        .unwrap_err();
    assert!(error.contains("funct3: 1"), "{error}");
    let error = image
        .verify_block(ENTRY_PC, 3, &[Site::branch(0, 1, 5, 6, ENTRY_PC + 8)])
        .unwrap_err();
    assert!(
        error.contains("unexpected control transfer 0x3880106f at 0x80000004"),
        "{error}"
    );
}

#[test]
fn rejects_undeclared_indirect_transfers_and_non_base_widths() {
    for (word, diagnostic) in [
        (0x0000_8067, "unexpected control transfer"),
        (0x0001_0001, "unsupported instruction width"),
        (0x0000_001f, "unsupported instruction width"),
    ] {
        let error = check_words(&[word], &[]).unwrap_err();
        assert!(error.contains(diagnostic), "{error}");
    }
}

#[test]
fn declared_publisher_at_zero_cannot_hide_a_missing_body() {
    let program = compile_evm_bytecode(&[]).unwrap();
    let normal_only = &program.machine_code()[..36];
    for (layout, pcs) in [
        (PublisherLayout::Symbolic, vec![0]),
        (
            PublisherLayout::SymbolicNormalOverflowOutOfGas,
            vec![ENTRY_PC, 0, 0],
        ),
    ] {
        let bytes = if pcs.len() == 1 { &[][..] } else { normal_only };
        assert!(verify_final_image(bytes, [], layout, &pcs).is_err());
    }
}

#[test]
fn rejects_missing_gas_stores_and_premature_status() {
    let compiled = compile_evm_bytecode(&[0x80]).unwrap();
    let pcs = compiled.termination_entry_pcs();
    for (index, &entry) in pcs.iter().enumerate() {
        let start = (entry - ENTRY_PC) as usize;
        let (stores, status): (&[usize], usize) = if index == 0 {
            (&[20], 28)
        } else {
            (&[20, 24], 32)
        };
        let rejects = |bytes: &[u8]| {
            let error = verify_final_image(
                bytes,
                [Fragment::MeteredDup(1)],
                PublisherLayout::SymbolicNormalUnderflowOverflowOutOfGas,
                pcs,
            )
            .unwrap_err();
            assert!(error.contains("publisher at"), "{error}");
        };
        for &store in stores {
            let mut bytes = compiled.machine_code().to_vec();
            bytes[start + store..start + store + 4].copy_from_slice(&NOP.to_le_bytes());
            rejects(&bytes);
        }
        // Publish the correct terminal status before either gas instruction.
        let gas_start = status - 12;
        let mut bytes = compiled.machine_code().to_vec();
        bytes[start + gas_start..start + status + 4].rotate_left(8);
        rejects(&bytes);
    }
}

#[test]
fn metered_stack_and_arithmetic_reject_corrupted_charge_words_and_targets() {
    for (opcode, fragment, layout, cost) in [
        (
            0x50,
            Fragment::MeteredPop,
            PublisherLayout::SymbolicNormalUnderflowOutOfGas,
            2,
        ),
        (
            0x80,
            Fragment::MeteredDup(1),
            PublisherLayout::SymbolicNormalUnderflowOverflowOutOfGas,
            3,
        ),
        (
            0x01,
            Fragment::MeteredArithmetic(ArithmeticCore::Add),
            PublisherLayout::SymbolicNormalUnderflowOutOfGas,
            3,
        ),
        (
            0x03,
            Fragment::MeteredArithmetic(ArithmeticCore::Sub),
            PublisherLayout::SymbolicNormalUnderflowOutOfGas,
            3,
        ),
    ] {
        let program = compile_evm_bytecode(&[opcode]).unwrap();
        let pcs = program.termination_entry_pcs();
        let verify = |bytes: &[u8]| verify_final_image(bytes, [fragment], layout, pcs);
        verify(program.machine_code()).unwrap();
        for (from, to, diagnostic) in [
            (
                format!("addi t2, zero, {cost}"),
                "addi t2, zero, 1",
                "expected 0x00",
            ),
            ("bgeu t0, t2".to_owned(), "bge t0, t2", "funct3: 7"),
            (
                "sub t0, t0, t2".to_owned(),
                "addi zero, zero, 0",
                "expected 0x407282b3",
            ),
            (
                "sub t0, t0, t2".to_owned(),
                "add t0, t0, t2",
                "expected 0x407282b3",
            ),
            (
                "sd t0, 32(t1)".to_owned(),
                "sd t0, 40(t1)",
                "expected 0x02533023",
            ),
            (
                "jal zero, out_of_gas_exit".to_owned(),
                "jal zero, binary_stack_underflow_exit",
                "targets",
            ),
            (
                "jal zero, normal_exit".to_owned(),
                "jal zero, binary_stack_underflow_exit",
                "targets",
            ),
        ] {
            let mutant = program.assembly().replacen(&from, to, 1);
            assert_ne!(mutant, program.assembly(), "opcode {opcode:#04x}, {from}");
            let bytes = assemble(&mutant, Arch::Rv64).unwrap();
            let error = verify(&bytes).unwrap_err();
            assert!(
                error.contains(diagnostic),
                "opcode {opcode:#04x}, {from}: {error}"
            );
        }
    }
}

#[test]
fn gas_rejects_malformed_charge_stack_and_publisher_words() {
    let compiled = compile_evm_bytecode(&[0x5a, 0]).unwrap();
    let pcs = compiled.termination_entry_pcs();
    let verify = |bytes: &[u8]| {
        verify_final_image(
            bytes,
            [Fragment::Gas, Fragment::Stop],
            PublisherLayout::SymbolicNormalOverflowOutOfGas,
            pcs,
        )
    };
    verify(compiled.machine_code()).unwrap();
    for (index, replacement, description) in [
        (2, "ld t0, 40(t1)", "charge load from published gas"),
        (3, "addi t2, zero, 3", "wrong cost"),
        (4, "bge t0, t2, 8", "signed charge guard"),
        (5, "addi zero, zero, 0", "missing OOG transfer"),
        (6, "add t0, t0, t2", "credit instead of debit"),
        (7, "sd t0, 40(t1)", "debit to published gas"),
        (8, "lui t0, 7", "wrong capacity"),
        (9, "sd t0, 0(s1)", "store before capacity guard"),
        (10, "bge s1, t0, 32", "signed capacity guard"),
        (11, "ld t0, 24(t1)", "reload of initial budget"),
        (11, "ld t0, 32(s0)", "reload from the stack"),
        (12, "sd t1, 0(s1)", "wrong low limb"),
        (13, "addi zero, zero, 0", "missing first upper store"),
        (14, "sd t0, 16(s1)", "nonzero second upper limb"),
        (15, "sd zero, 16(s1)", "wrong third upper limb offset"),
        (16, "addi s1, s1, 64", "wrong pointer increment"),
        (17, "jal zero, 12", "continuation skips STOP"),
        (18, "jal zero, 8", "overflow targets normal publisher"),
    ] {
        let mut bytes = compiled.machine_code().to_vec();
        let offset = index * 4;
        let word = assemble(replacement, Arch::Rv64).unwrap();
        assert_ne!(bytes[offset..offset + 4], word, "{description}");
        bytes[offset..offset + 4].copy_from_slice(&word);
        let error = verify(&bytes).unwrap_err();
        assert!(
            error.contains(&format!("{:#x}", ENTRY_PC + offset as u64)),
            "{description}: {error}"
        );
    }
    for (role, &pc) in pcs.iter().enumerate() {
        let start = (pc - ENTRY_PC) as usize;
        let sentinel = if role == 0 { 32 } else { 36 };
        for offset in [20, sentinel - 4, sentinel] {
            let mut bytes = compiled.machine_code().to_vec();
            bytes[start + offset..start + offset + 4].copy_from_slice(&NOP.to_le_bytes());
            let error = verify(&bytes).unwrap_err();
            assert!(error.contains("publisher at"), "{error}");
        }
    }
}

const METERED_MIXED_FRAGMENTS: [Fragment; 6] = [
    Fragment::MeteredPush1(7),
    Fragment::MeteredDup(1),
    Fragment::MeteredPop,
    Fragment::MeteredArithmetic(ArithmeticCore::Add),
    Fragment::MeteredArithmetic(ArithmeticCore::Sub),
    Fragment::Stop,
];
// PUSH1 76, DUP1 96, POP 48, ADD/SUB 204 each, STOP 4.
// Then Normal (36 bytes), Underflow (40), Overflow (40), OOG (40).
const METERED_MIXED_PCS: [u64; 4] = [
    ENTRY_PC + 632,
    ENTRY_PC + 668,
    ENTRY_PC + 708,
    ENTRY_PC + 748,
];
const METERED_MIXED_LAYOUT: PublisherLayout =
    PublisherLayout::SymbolicNormalUnderflowOverflowOutOfGas;

fn replace_word(bytes: &mut [u8], offset: usize, word: u32) {
    bytes[offset..offset + 4].copy_from_slice(&word.to_le_bytes());
}

#[test]
fn rejects_wrong_roles_and_local_anchors_in_reassembled_mixed_image() {
    let program = compile_evm_bytecode(MIXED_INPUT).unwrap();
    let code = program.machine_code();
    let verify = |bytes: &[u8]| {
        verify_final_image(
            bytes,
            METERED_MIXED_FRAGMENTS,
            METERED_MIXED_LAYOUT,
            &METERED_MIXED_PCS,
        )
    };
    verify(code).unwrap();
    for (offset, instruction, diagnostic) in [
        (68, "jal zero, 12", "expected 0x8000004c"),
        (164, "jal zero, 544", "expected 0x8000029c"),
        (168, "jal zero, 500", "expected 0x800002c4"),
        (272, "jal ra, 20", "expected 0x80000120"),
        (476, "jal zero, 16", "Jal { rd: 0 }, expected Jal { rd: 1 }"),
        (
            420,
            "jalr zero, 4(ra)",
            "word 0x00408067, expected 0x00008067",
        ),
        (
            276,
            "addi s1, s1, -64",
            "word 0xfc048493, expected 0xfe048493",
        ),
        (628, "jal zero, 40", "expected 0x80000278"),
    ] {
        let word = assemble(instruction, Arch::Rv64).unwrap();
        assert_eq!(word.len(), 4);
        let mut bytes = code.to_vec();
        assert_ne!(bytes[offset..offset + 4], word);
        bytes[offset..offset + 4].copy_from_slice(&word);
        let error = verify(&bytes).unwrap_err();
        assert!(error.contains(diagnostic), "byte {offset}: {error}");
    }
}

#[test]
fn verifies_fragment_and_publisher_inventory_and_publication_roles() {
    let program = compile_evm_bytecode(MIXED_INPUT).unwrap();
    let code = program.machine_code();
    let pcs = METERED_MIXED_PCS;
    let verify = |bytes: &[u8], fragments: &[Fragment], pcs: &[u64]| {
        verify_final_image(bytes, fragments.iter().copied(), METERED_MIXED_LAYOUT, pcs)
    };
    assert_eq!(program.termination_entry_pcs(), pcs);
    assert_eq!(code.len(), 788);
    let mut assembler = asm_rs::Assembler::new(Arch::Rv64);
    assembler
        .base_address(ENTRY_PC)
        .emit(program.assembly())
        .unwrap();
    let reassembled = assembler.finish().unwrap();
    assert_eq!(reassembled.bytes(), code);
    for (label, offset) in [
        ("guest_push1_0", 0),
        ("guest_dup1_1", 76),
        ("guest_pop_2", 172),
        ("guest_arithmetic_3", 220),
        ("arith_core_3", 288),
        ("guest_arithmetic_4", 424),
        ("arith_core_4", 492),
        ("guest_stop", 628),
        ("normal_exit", 632),
        ("binary_stack_underflow_exit", 668),
        ("push1_stack_overflow_exit", 708),
        ("out_of_gas_exit", 748),
    ] {
        assert_eq!(
            reassembled.label_address(label),
            Some(ENTRY_PC + offset),
            "{label}"
        );
    }
    verify(code, &METERED_MIXED_FRAGMENTS, &pcs).unwrap();

    assert!(verify(code, &METERED_MIXED_FRAGMENTS[..5], &pcs).is_err());
    let mut duplicate = METERED_MIXED_FRAGMENTS.to_vec();
    duplicate.insert(3, Fragment::MeteredPop);
    assert!(verify(code, &duplicate, &pcs).is_err());
    assert!(verify(code, &METERED_MIXED_FRAGMENTS, &pcs[..3]).is_err());
    for wrong in [
        [pcs[0], pcs[1], pcs[1], pcs[3]],
        [pcs[0], pcs[2], pcs[1], pcs[3]],
        [pcs[0] + 2, pcs[1], pcs[2], pcs[3]],
    ] {
        assert!(verify(code, &METERED_MIXED_FRAGMENTS, &wrong).is_err());
    }

    let mut bytes = code.to_vec();
    // Swap whole bodies while keeping all publisher addresses unchanged.
    bytes[668..748].rotate_left(40);
    let error = verify(&bytes, &METERED_MIXED_FRAGMENTS, &pcs).unwrap_err();
    assert!(error.contains("Underflow publisher"), "{error}");
    bytes.copy_from_slice(code);
    // Move status materialization and store ahead of the two gas instructions.
    bytes[648..664].rotate_left(8);
    let error = verify(&bytes, &METERED_MIXED_FRAGMENTS, &pcs).unwrap_err();
    assert!(error.contains("Normal publisher"), "{error}");
    bytes.copy_from_slice(code);
    bytes.extend(NOP.to_le_bytes());
    let error = verify(&bytes, &METERED_MIXED_FRAGMENTS, &pcs).unwrap_err();
    assert!(
        error.contains("unexpected image bytes after publisher end"),
        "{error}"
    );
}

#[test]
fn declaration_scan_and_fixed_layout_reject_different_dup1_faults() {
    let program = compile_evm_bytecode(&[0x80]).unwrap();
    let pcs = [96, 132, 172, 212].map(|offset| ENTRY_PC + offset);
    let branch = |site, target, rs1, rs2| DeclaredTransfer {
        site_pc: ENTRY_PC + site,
        target_pc: ENTRY_PC + target,
        kind: Transfer::Branch {
            funct3: 7,
            rs1,
            rs2,
        },
    };
    let jal = |site, target| DeclaredTransfer {
        site_pc: ENTRY_PC + site,
        target_pc: ENTRY_PC + target,
        kind: Transfer::Jal { rd: 0 },
    };
    let mut declarations = [
        branch(16, 24, 5, 7),
        jal(20, 212),
        branch(32, 88, 8, 9),
        branch(44, 92, 9, 5),
        jal(84, 96),
        jal(88, 132),
        jal(92, 172),
    ];
    let scan =
        |bytes: &[u8], decls: &[DeclaredTransfer]| verify_declared_transfers(bytes, pcs[0], decls);
    let fixed = |bytes: &[u8]| {
        verify_final_image(bytes, [Fragment::MeteredDup(1)], METERED_MIXED_LAYOUT, &pcs)
    };
    scan(program.machine_code(), &declarations).unwrap();
    fixed(program.machine_code()).unwrap();

    let mut bytes = program.machine_code().to_vec();
    replace_word(&mut bytes, 88, 0x0540_006f); // +84 -> Overflow
    replace_word(&mut bytes, 92, 0x0280_006f); // +40 -> Underflow
    let expected_error = "transfer at 0x80000058 targets 0x800000ac, expected 0x80000084";
    let error = scan(&bytes, &declarations).unwrap_err();
    assert!(error.contains(expected_error), "{error}");
    declarations[5] = jal(88, 172);
    declarations[6] = jal(92, 132);
    scan(&bytes, &declarations).unwrap();
    let error = fixed(&bytes).unwrap_err();
    assert!(error.contains(expected_error), "{error}");
}

#[test]
fn assembler_replays_historical_numeric_jal_ceiling_and_signed_transfer() {
    // LF-026 numeric distances for the last accepted 46-PUSH1 EOF/STOP images.
    for (distance, word) in [(2020, 0x7e40_006f_u32), (2024, 0x7e80_006f)] {
        let bytes = assemble(&format!("jal zero, {distance}"), Arch::Rv64).unwrap();
        assert_eq!(bytes, word.to_le_bytes());
    }
    // LF-026 Phase 0 distances, the retired linker oracle's later
    // distances and the first rejection in the historical POP capacity probe.
    // Numeric parsing fails even though these J-type words fit.
    for (distance, word) in [
        (2048, 0x0010_006f),
        (2056, 0x0090_006f),
        (2060, 0x00d0_006f),
        (2064, 0x0110_006f),
        (2068, 0x0150_006f),
    ] {
        let error = assemble(&format!("jal zero, {distance}"), Arch::Rv64).unwrap_err();
        assert!(
            format!("{error:?}").contains(&format!(
                "ImmediateOverflow {{ value: {distance}, min: -2048, max: 2047"
            )),
            "{error:?}"
        );
        let padding = "nop\n".repeat(distance / 4 - 1);
        let bytes = assemble(
            &format!("jal zero, destination\n{padding}destination:\nnop\n"),
            Arch::Rv64,
        )
        .unwrap();
        assert_eq!(bytes.len(), distance + 4);
        assert_eq!(bytes[..4], u32::to_le_bytes(word));
        assert_eq!(
            decode_transfer(ENTRY_PC, word),
            Ok((Transfer::Jal { rd: 0 }, distance as i32))
        );
    }
    // LF-027 sign bit omitted by both historical handwritten encoders.
    let bytes = assemble("destination: nop\njal zero, destination\n", Arch::Rv64).unwrap();
    assert_eq!(bytes[4..], 0xffdf_f06f_u32.to_le_bytes());
    let mut mutant = bytes.clone();
    replace_word(&mut mutant, 4, 0x7fdf_f06f);
    let site = [Site::jal(1, 0, ENTRY_PC)];
    let verify = |bytes| {
        Image {
            bytes,
            base_pc: ENTRY_PC,
        }
        .verify_block(ENTRY_PC, 2, &site)
    };
    verify(&bytes).unwrap();
    let error = verify(&mutant).unwrap_err();
    assert!(error.contains("0x80100000"), "{error}");
}

#[test]
fn rejects_single_word_corruption_across_all_fragments_and_publishers() {
    let immediate = std::array::from_fn(|index| (index as u8 + 1) * 7);
    let bytecode: Vec<_> = [0x60, 7, 0x7f]
        .into_iter()
        .chain(immediate)
        .chain([0x5f, 0x80, 0x50, 0x5a, 0x01, 0x03, 0x00])
        .collect();
    let fragments = [
        Fragment::MeteredPush1(7),
        Fragment::MeteredWidePush {
            width: 32,
            expected: immediate,
        },
        Fragment::MeteredPush0,
        Fragment::MeteredDup(1),
        Fragment::MeteredPop,
        Fragment::Gas,
        Fragment::MeteredArithmetic(ArithmeticCore::Add),
        Fragment::MeteredArithmetic(ArithmeticCore::Sub),
        Fragment::Stop,
    ];
    let program = compile_evm_bytecode(&bytecode).unwrap();
    let canonical = program.machine_code();
    let verify = |bytes: &[u8]| {
        verify_final_image(
            bytes,
            fragments,
            METERED_MIXED_LAYOUT,
            program.termination_entry_pcs(),
        )
    };
    verify(canonical).unwrap();

    // The original AUD-001 sweep replaces each word with NOP and flips bit 20.
    let mut bytes = canonical.to_vec();
    let mut attempted = 0;
    let mut accepted = Vec::new();
    let (words, remainder) = canonical.as_chunks::<4>();
    assert!(remainder.is_empty());
    for (index, &word) in words.iter().enumerate() {
        let original = u32::from_le_bytes(word);
        for replacement in [NOP, original ^ (1 << 20)] {
            if replacement == original {
                continue;
            }
            attempted += 1;
            replace_word(&mut bytes, index * 4, replacement);
            if verify(&bytes).is_ok() {
                accepted.push((index, original, replacement));
            }
        }
        replace_word(&mut bytes, index * 4, original);
    }
    assert_eq!(attempted, 594);
    assert!(
        accepted.is_empty(),
        "{} of {attempted} mutations accepted (word index, original, replacement): {accepted:#x?}",
        accepted.len()
    );
    println!(
        "{attempted} nonidentity mutations rejected across {} words",
        words.len()
    );
}

#[test]
fn mstore_and_resource_publisher_reject_each_corrupted_word() {
    let code = [0x52, 0x00];
    let compiled = compile_evm_bytecode(&code).unwrap();
    let entries = compiled.termination_entry_pcs();
    let bytes = compiled.machine_code();
    let verify = |bytes: Vec<u8>, entries: &[u64]| {
        VerifiedImage::new(
            bytes,
            [Fragment::Mstore, Fragment::Stop].into_iter(),
            entries.to_vec(),
        )
    };
    assert!(verify(bytes.to_vec(), entries).is_ok());
    for index in 0..bytes.len() / 4 {
        let mut mutation = bytes.to_vec();
        mutation[4 * index + 3] ^= 0x80;
        assert!(verify(mutation, entries).is_err(), "word {index}");
    }
    let mut extra = bytes.to_vec();
    extra.extend(0x00fe_0023_u32.to_le_bytes()); // sb into the former tail
    assert!(verify(extra, entries).is_err());
    let mut wrong_role = entries.to_vec();
    wrong_role.swap(1, 3);
    assert!(verify(bytes.to_vec(), &wrong_role).is_err());
}

#[test]
fn physical_pc_graph_rejects_a_cycle_and_shared_arithmetic_return() {
    fn bytes(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|word| word.to_le_bytes()).collect()
    }
    assert!(verify_physical_pc_graph(&bytes(&[0x0000_006f]))
        .unwrap_err()
        .contains("cycle"));
    let mut words = vec![NOP; 36];
    words[0] = 0x0080_00ef; // jal ra, +8
    words[1] = 0x0040_00ef; // jal ra, +4 (same leaf)
    words[35] = LEAF_RETURN;
    assert!(verify_physical_pc_graph(&bytes(&words))
        .unwrap_err()
        .contains("shared leaf"));
}

#[test]
fn shl_shr_reject_coherent_and_machine_mutations() {
    for (opcode, other) in [(0x1b, 0x1c), (0x1c, 0x1b)] {
        let code = [opcode];
        let decoded = crate::decode_detailed(&code).unwrap();
        let expected = Fragment::from_decoded(&decoded[0], &code).unwrap();
        let program = compile_evm_bytecode(&code).unwrap();
        let canonical = program.machine_code();
        let entries = program.termination_entry_pcs();
        let verify =
            |bytes: Vec<u8>| VerifiedImage::new(bytes, [expected].into_iter(), entries.to_vec());
        verify(canonical.to_vec()).unwrap();
        verify_physical_pc_graph(canonical).unwrap();
        assert_eq!(
            entries,
            &[ENTRY_PC + 141 * 4, ENTRY_PC + 150 * 4, ENTRY_PC + 160 * 4]
        );
        assert_eq!(canonical.len() / 4, 170);

        // Sweep every bit of every word, plus NOP substitution, including
        // the static charge, both exits and all three publishers.
        let mut attempted = 0;
        for (index, word) in canonical.as_chunks::<4>().0.iter().enumerate() {
            let original = u32::from_le_bytes(*word);
            for replacement in (0..32).map(|bit| original ^ (1 << bit)).chain([NOP]) {
                assert_ne!(replacement, original);
                let mut bytes = canonical.to_vec();
                replace_word(&mut bytes, index * 4, replacement);
                assert!(
                    verify(bytes).is_err(),
                    "opcode {opcode:#04x} word {index}: {original:#010x} -> {replacement:#010x}"
                );
                attempted += 1;
            }
        }
        assert_eq!(attempted, 5610);
        println!("opcode {opcode:#04x}: rejected {attempted} mutations across 170 words");

        let neighbor = compile_evm_bytecode(&[other]).unwrap();
        assert_eq!(neighbor.termination_entry_pcs(), entries);
        assert!(verify(neighbor.machine_code().to_vec()).is_err());
        assert!(Fragment::from_decoded(&decoded[0], &[other]).is_err());
        assert!(Fragment::from_decoded(&decoded[0], &[]).is_err());
    }
}

#[test]
fn mstore_rejects_semantic_mutations_and_wrong_arithmetic_return() {
    let code = [0x52, 0x01, 0x03, 0x52];
    let compiled = compile_evm_bytecode(&code).unwrap();
    let original = compiled.machine_code();
    let entries = compiled.termination_entry_pcs();
    let expected = [
        Fragment::Mstore,
        Fragment::MeteredArithmetic(ArithmeticCore::Add),
        Fragment::MeteredArithmetic(ArithmeticCore::Sub),
        Fragment::Mstore,
    ];
    let verify = |bytes| VerifiedImage::new(bytes, expected.into_iter(), entries.to_vec());
    assert!(verify(original.to_vec()).is_ok());
    for (name, word, mask) in [
        ("depth branch polarity", 9, 1 << 12),
        ("upper limb slot", 10, 8 << 20),
        ("range operand", 24, 1 << 20),
        ("multiply operand", 30, 1 << 20),
        ("multiply high result register", 30, 1 << 7),
        ("square high shift", 32, 1 << 20),
        ("rounded end shift", 26, 1 << 20),
        ("delta subtraction", 46, 1 << 30),
        ("affordability equality", 47, 1 << 12),
        ("capacity metadata offset", 50, 8 << 20),
        ("capacity polarity", 51, 1 << 12),
        ("value limb", 58, 8 << 20),
        ("byte extraction", 59, 8 << 20),
        ("store width", 60, 1 << 12),
        ("store address", 60, 1 << 7),
        ("active extent value", 127, 1 << 20),
        ("old leaf return register", 133 + 50, 1 << 15),
    ] {
        let mut bytes = original.to_vec();
        let encoded = &mut bytes.as_chunks_mut::<4>().0[word];
        *encoded = (u32::from_le_bytes(*encoded) ^ mask).to_le_bytes();
        assert!(verify(bytes).is_err(), "{name}");
    }

    let mut bytes = original.to_vec();
    let resource = ((entries.last().unwrap() - ENTRY_PC) / 4) as usize;
    bytes
        .as_chunks_mut::<4>()
        .0
        .swap(resource + 4, resource + 5);
    assert!(
        verify(bytes).is_err(),
        "marker published before tag and count merge"
    );
}

#[test]
fn indexed_swap_verifier_checks_source_and_all_machine_words() {
    for distance in 1..=16u8 {
        let code = [0x8f + distance];
        let decoded = crate::decode_detailed(&code).unwrap();
        let expected = Fragment::from_decoded(&decoded[0], &code).unwrap();
        let program = compile_evm_bytecode(&code).unwrap();
        let canonical = program.machine_code();
        let entries = program.termination_entry_pcs();
        let verify = |bytes: Vec<u8>, fragment| {
            VerifiedImage::new(bytes, [fragment].into_iter(), entries.to_vec())
        };
        verify(canonical.to_vec(), expected).unwrap();
        verify_physical_pc_graph(canonical).unwrap();
        assert_eq!(entries, &[ENTRY_PC + 112, ENTRY_PC + 148, ENTRY_PC + 188]);
        assert_eq!(program.instruction_limit(), 57);
        for (index, word) in canonical.as_chunks::<4>().0.iter().enumerate() {
            let original = u32::from_le_bytes(*word);
            for replacement in [NOP, original ^ (1 << 20)] {
                if original == replacement {
                    continue;
                }
                let mut bytes = canonical.to_vec();
                replace_word(&mut bytes, index * 4, replacement);
                assert!(
                    verify(bytes, expected).is_err(),
                    "SWAP{distance} word {index}"
                );
            }
        }
        let other = if distance == 16 { 15 } else { distance + 1 };
        let neighbor = compile_evm_bytecode(&[other + 0x8f]).unwrap();
        assert_eq!(neighbor.termination_entry_pcs(), entries);
        assert!(verify(neighbor.machine_code().to_vec(), expected).is_err());
        for invalid in [0, other, 17, 255] {
            assert!(Fragment::from_decoded(
                &DecodedInstruction::Swap {
                    index: invalid,
                    offset: 0
                },
                &code
            )
            .is_err());
        }
        for invalid in [0, 17, 255] {
            assert!(verify(canonical.to_vec(), Fragment::MeteredSwap(invalid)).is_err());
        }
    }
    for code in [vec![], vec![0x8f], vec![0xa0]] {
        assert!(Fragment::from_decoded(
            &DecodedInstruction::Swap {
                index: 1,
                offset: 0
            },
            &code
        )
        .is_err());
    }
}

#[test]
fn combined_indexed_stack_image_graph_and_transfers() {
    let code: Vec<_> = (1..=16).flat_map(|n| [0x7f + n, 0x8f + n]).collect();
    let decoded = crate::decode_detailed(&code).unwrap();
    let fragments: Vec<_> = decoded
        .iter()
        .map(|instruction| Fragment::from_decoded(instruction, &code).unwrap())
        .collect();
    let program = compile_evm_bytecode(&code).unwrap();
    let canonical = program.machine_code();
    let entries = program.termination_entry_pcs();
    assert_eq!(
        entries,
        &[
            ENTRY_PC + 847 * 4,
            ENTRY_PC + 856 * 4,
            ENTRY_PC + 866 * 4,
            ENTRY_PC + 876 * 4
        ]
    );
    let verify =
        |bytes: Vec<u8>| VerifiedImage::new(bytes, fragments.iter().copied(), entries.to_vec());
    verify(canonical.to_vec()).unwrap();
    verify_physical_pc_graph(canonical).unwrap();
    // DUP1's continuation at word 21 must enter SWAP1 at word 24.
    // A valid forward JAL to DUP2 at word 52 would skip SWAP1.
    let mut bypass = canonical.to_vec();
    replace_word(&mut bypass, 21 * 4, 0x07c0_006f);
    verify_physical_pc_graph(&bypass).unwrap();
    assert!(verify(bypass).is_err());
    // An otherwise valid neighboring SWAP encoding changes the first swap's semantics.
    let mut neighbor = code.clone();
    neighbor[1] = 0x91;
    let neighbor_program = compile_evm_bytecode(&neighbor).unwrap();
    assert_eq!(neighbor_program.termination_entry_pcs(), entries);
    assert!(verify(neighbor_program.machine_code().to_vec()).is_err());
    let mut sentinel = canonical.to_vec();
    let last = sentinel.len() - 4;
    replace_word(&mut sentinel, last, 0x0003_0067); // jalr zero, 0(t1)
    assert!(verify(sentinel).is_err());
}

#[test]
fn comparison_bitwise_verifier_checks_source_and_every_word() {
    let ops = [0x10, 0x11, 0x12, 0x14, 0x15, 0x16, 0x17, 0x19];
    for (opcode, body_words) in ops.into_iter().zip([32, 32, 32, 35, 25, 29, 29, 23]) {
        let code = [opcode];
        let decoded = crate::decode_detailed(&code).unwrap();
        let expected = Fragment::from_decoded(&decoded[0], &code).unwrap();
        let program = compile_evm_bytecode(&code).unwrap();
        let canonical = program.machine_code();
        let entries = program.termination_entry_pcs();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0], ENTRY_PC + body_words * 4);
        let verify = |bytes: Vec<u8>, fragment| {
            VerifiedImage::new(bytes, [fragment].into_iter(), entries.to_vec())
        };
        verify(canonical.to_vec(), expected).unwrap();
        verify_physical_pc_graph(canonical).unwrap();
        for (index, word) in canonical.as_chunks::<4>().0.iter().enumerate() {
            let original = u32::from_le_bytes(*word);
            for replacement in [NOP, original ^ (1 << 20)] {
                if original == replacement {
                    continue;
                }
                let mut bytes = canonical.to_vec();
                replace_word(&mut bytes, index * 4, replacement);
                assert!(
                    verify(bytes, expected).is_err(),
                    "opcode {opcode:02x} word {index}"
                );
            }
        }
        for other in ops.into_iter().filter(|&other| other != opcode) {
            let neighbor = compile_evm_bytecode(&[other]).unwrap();
            assert!(Fragment::from_decoded(&decoded[0], &[other]).is_err());
            if neighbor.termination_entry_pcs() == entries {
                assert!(verify(neighbor.machine_code().to_vec(), expected).is_err());
            }
        }
        assert!(Fragment::from_decoded(&decoded[0], &[]).is_err());
    }
}

#[test]
fn p1_w1_rejects_forged_source_bytes_and_push_values() {
    use alloy_primitives::U256;

    let mut accepted = Vec::new();
    let mut check = |instruction: DecodedInstruction, source: &[u8]| {
        if Fragment::from_decoded(&instruction, source).is_ok() {
            accepted.push(format!("{instruction:?} against {source:02x?}"));
        }
    };
    for (opcode, wrong) in [
        (0x00, &[0x01][..]),
        (0x01, &[0x03][..]),
        (0x03, &[0x01][..]),
        (0x50, &[0x00][..]),
        (0x5a, &[0x00][..]),
        (0x52, &[0x51][..]),
        (0xf3, &[0x00][..]),
        (0x5f, &[0x60, 0][..]),
        (0x60, &[0x61, 5, 0][..]),
        (0x61, &[0x60, 1, 2][..]),
    ] {
        let instruction = crate::decode_detailed(&[opcode]).unwrap()[0];
        check(instruction, wrong);
        if opcode != 0x61 {
            check(instruction, &[]);
        }
    }
    check(
        DecodedInstruction::Push {
            value: U256::from(99),
            opcode: 0x60,
            offset: 0,
        },
        &[0x60, 5],
    );
    assert!(
        accepted.is_empty(),
        "accepted forged instructions:\n{}",
        accepted.join("\n")
    );
}

#[test]
fn p1_w2_rejects_invalid_push_without_panicking() {
    use alloy_primitives::U256;

    let mut failures = Vec::new();
    for (opcode, offset, source) in [
        (0x61, 0, &[][..]),
        (0x61, 5, &[0x61, 1, 2][..]),
        (0x01, 0, &[0x01][..]),
        (0x60, usize::MAX, &[0x60][..]),
        (0x61, 3, &[0x61, 1, 2][..]),
        (0x61, usize::MAX, &[0x61][..]),
        (0x00, 0, &[0x00][..]),
        (0x5e, 0, &[0x5e][..]),
        (0x80, 0, &[0x80][..]),
    ] {
        let instruction = DecodedInstruction::Push {
            value: U256::ZERO,
            opcode,
            offset,
        };
        let outcome = std::panic::catch_unwind(|| Fragment::from_decoded(&instruction, source));
        match outcome {
            Ok(Err(_)) => (),
            Ok(Ok(_)) => failures.push(format!("{instruction:?}: accepted")),
            Err(_) => failures.push(format!("{instruction:?}: panicked")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn p1_decoded_fixture_checks_every_admitted_opcode_and_push_value() {
    use alloy_primitives::U256;

    for opcode in 0u8..=255 {
        let mut source = vec![opcode];
        if (0x60..=0x7f).contains(&opcode) {
            source.extend(1..=opcode - 0x5f);
        }
        let Ok(decoded) = crate::decode_detailed(&source) else {
            continue;
        };
        let instruction = decoded[0];
        assert!(Fragment::from_decoded(&instruction, &source).is_ok());
        assert!(
            Fragment::from_decoded(&instruction, &[]).is_err(),
            "{instruction:?}"
        );

        let mut wrong = source.clone();
        wrong[0] = opcode.wrapping_add(1);
        assert!(
            Fragment::from_decoded(&instruction, &wrong).is_err(),
            "{instruction:?}"
        );

        let mut shifted = vec![0x5f];
        shifted.extend_from_slice(&source);
        let shifted_instruction = crate::decode_detailed(&shifted).unwrap()[1];
        assert!(Fragment::from_decoded(&shifted_instruction, &shifted).is_ok());
        assert!(Fragment::from_decoded(&shifted_instruction, &[opcode]).is_err());
        shifted[1] = opcode.wrapping_add(1);
        assert!(Fragment::from_decoded(&shifted_instruction, &shifted).is_err());

        if let DecodedInstruction::Push {
            value,
            opcode,
            offset,
        } = instruction
        {
            let forged = DecodedInstruction::Push {
                value: value ^ U256::ONE,
                opcode,
                offset,
            };
            assert!(
                Fragment::from_decoded(&forged, &source).is_err(),
                "{forged:?}"
            );
        }
    }
}

fn p1_assert_scanner_parity(bytecode: &[u8]) -> bool {
    let expected = expected_fragments_from_bytecode(bytecode);
    match crate::decode_detailed(bytecode) {
        Ok(decoded) => {
            let fragments = decoded
                .iter()
                .map(|op| Fragment::from_decoded(op, bytecode).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(expected.unwrap(), fragments, "{bytecode:02x?}");
            let program = compile_evm_bytecode(bytecode).unwrap();
            assert!(
                VerifiedImage::from_bytecode(
                    program.machine_code().to_vec(),
                    bytecode,
                    program.termination_entry_pcs().to_vec(),
                )
                .is_ok(),
                "{bytecode:02x?}"
            );
            true
        }
        Err(error) => {
            assert_eq!(expected.unwrap_err(), error.to_string(), "{bytecode:02x?}");
            false
        }
    }
}

#[test]
fn p1_raw_scanner_matches_decoder_for_all_256_opcodes() {
    let admitted = (0u8..=255)
        .filter(|&opcode| p1_assert_scanner_parity(&[opcode]))
        .count();
    assert_eq!(admitted, 87);
    assert_eq!(256 - admitted, 169);
}

#[test]
fn p1_raw_scanner_respects_push_widths_padding_and_terminal_cutoffs() {
    for width in 0..=32u8 {
        let mut complete = vec![0x5f + width];
        complete.extend(
            [0x00, 0xf3, 0xfe, 0x50]
                .into_iter()
                .cycle()
                .take(width as usize),
        );
        assert!(p1_assert_scanner_parity(&complete));
        let mut followed = complete.clone();
        followed.extend([0x50, 0x00, 0xfe]);
        assert!(p1_assert_scanner_parity(&followed));
        if width != 0 {
            assert!(p1_assert_scanner_parity(&complete[..complete.len() - 1]));
            assert!(p1_assert_scanner_parity(&complete[..1]));
        }
    }
    for bytecode in [&[][..], &[0x00, 0xfe], &[0x60, 5, 0xf3, 0xfe]] {
        assert!(p1_assert_scanner_parity(bytecode));
    }
    assert!(!p1_assert_scanner_parity(&[0x60, 0xfe, 0xfe]));
}

#[test]
fn p1_raw_image_boundary_rejects_coherent_alternate_images_and_mutations() {
    // Each alternate is an otherwise valid compiled image, including its own
    // consistent publisher inventory and control transfers.
    for (source, alternate) in [
        (&[0x03][..], &[0x01][..]),
        (&[0x60, 5, 0x50], &[0x60, 5]),
        (&[0x60, 5, 0x00], &[0x60, 5]),
        (&[0x61, 1, 0x50], &[0x60, 1, 0x50]),
        (&[0x60, 5], &[0x60, 6]),
        (&[0x61, 1, 0x50], &[0x61, 1, 0x51]),
        (&[0x60, 1, 0x60, 2], &[0x60, 2, 0x60, 1]),
        (&[0x80], &[0x81]),
        (&[0x33], &[0x34]),
        (&[0xfe], &[0x00]),
    ] {
        let program = compile_evm_bytecode(alternate).unwrap();
        let bytes = program.machine_code().to_vec();
        let pcs = program.termination_entry_pcs().to_vec();
        assert!(VerifiedImage::from_bytecode(bytes.clone(), alternate, pcs.clone()).is_ok());
        assert!(
            VerifiedImage::from_bytecode(bytes, source, pcs).is_err(),
            "source {source:02x?}, alternate {alternate:02x?}"
        );
    }
    let program = compile_evm_bytecode(MIXED_INPUT).unwrap();
    let mut bytes = program.machine_code().to_vec();
    let mut pcs = program.termination_entry_pcs().to_vec();
    replace_word(&mut bytes, 0, NOP);
    assert!(VerifiedImage::from_bytecode(bytes, MIXED_INPUT, pcs.clone()).is_err());
    pcs[0] += 4;
    assert!(
        VerifiedImage::from_bytecode(program.machine_code().to_vec(), MIXED_INPUT, pcs).is_err()
    );
}

#[test]
fn p1_l1_raw_boundary_rejects_same_inventory_post_terminal_and_truncated_push_forgeries() {
    use alloy_primitives::U256;

    // PUSH-immediate forgery sharing identical publisher inventory [Normal, Overflow, OutOfGas].
    let source = &[0x61, 0x01, 0x5f][..];
    let alternate = &[0x60, 0x01, 0x5f][..];
    let canonical = compile_evm_bytecode(source).unwrap();
    let alt_program = compile_evm_bytecode(alternate).unwrap();
    assert_eq!(
        canonical.termination_entry_pcs().len(),
        alt_program.termination_entry_pcs().len()
    );
    let error = VerifiedImage::from_bytecode(
        alt_program.machine_code().to_vec(),
        source,
        alt_program.termination_entry_pcs().to_vec(),
    )
    .unwrap_err();
    assert!(
        !error.contains("incorrect publisher count"),
        "expected word/layout rejection past publisher-count check, got: {error}"
    );

    // Post-terminal instruction forgery against compiled images for STOP and RETURN.
    for (source, alternate) in [
        (&[0x00, 0x01][..], &[0x01][..]),
        (&[0x60, 5, 0xf3, 0x01][..], &[0x60, 5, 0x01][..]),
    ] {
        let alt_program = compile_evm_bytecode(alternate).unwrap();
        assert!(
            VerifiedImage::from_bytecode(
                alt_program.machine_code().to_vec(),
                source,
                alt_program.termination_entry_pcs().to_vec(),
            )
            .is_err(),
            "source {source:02x?}, alternate {alternate:02x?}"
        );
    }

    // Incorrect truncated-PUSH alignment: right-aligned value instead of right-zero-padded.
    let mut right_aligned_push32 = vec![0x7f];
    right_aligned_push32.extend([0u8; 31]);
    right_aligned_push32.push(0x01);
    for (source, alternate, opcode, expected_error) in [
        (
            &[0x61, 0x01][..],
            &[0x61, 0x00, 0x01][..],
            0x61u8,
            "incorrect PUSH2 value",
        ),
        (
            &[0x7f, 0x01][..],
            right_aligned_push32.as_slice(),
            0x7fu8,
            "incorrect PUSH32 value",
        ),
    ] {
        let canonical = compile_evm_bytecode(source).unwrap();
        let alt_program = compile_evm_bytecode(alternate).unwrap();
        assert_eq!(
            canonical.machine_code().len(),
            alt_program.machine_code().len()
        );
        assert_eq!(
            canonical.termination_entry_pcs(),
            alt_program.termination_entry_pcs()
        );
        let error = VerifiedImage::from_bytecode(
            alt_program.machine_code().to_vec(),
            source,
            alt_program.termination_entry_pcs().to_vec(),
        )
        .unwrap_err();
        assert!(
            error.contains(expected_error),
            "source {source:02x?}: expected {expected_error:?}, got: {error}"
        );
        assert!(Fragment::from_decoded(
            &DecodedInstruction::Push {
                value: U256::ONE,
                opcode,
                offset: 0,
            },
            source,
        )
        .is_err());
    }
    assert!(Fragment::from_decoded(
        &DecodedInstruction::Push {
            value: U256::ONE,
            opcode: 0x60,
            offset: 0,
        },
        &[0x60],
    )
    .is_err());
}

#[test]
fn p1_l1_from_bytecode_rejects_degenerate_inputs_without_panicking() {
    use crate::rv64::memory::EXIT_PC;

    let mut failures = Vec::new();
    let mut expect_reject_no_panic =
        |label: &str, bytes: Vec<u8>, bytecode: &[u8], pcs: Vec<u64>| {
            let outcome =
                std::panic::catch_unwind(|| VerifiedImage::from_bytecode(bytes, bytecode, pcs));
            match outcome {
                Ok(Err(_)) => (),
                Ok(Ok(_)) => failures.push(format!("{label}: unexpectedly accepted")),
                Err(_) => failures.push(format!("{label}: panicked")),
            }
        };

    // Empty, unaligned, and oversized image buffers.
    for (name, bytecode) in [
        ("eof", &[][..]),
        ("stop", &[0x00][..]),
        ("mstore", &[0x52][..]),
        ("return", &[0xf3][..]),
        ("invalid", &[0xfe][..]),
    ] {
        expect_reject_no_panic(&format!("empty bytes/{name}"), vec![], bytecode, vec![]);
        expect_reject_no_panic(
            &format!("empty bytes with pc/{name}"),
            vec![],
            bytecode,
            vec![ENTRY_PC],
        );
        for len in [1usize, 2, 3, 5] {
            expect_reject_no_panic(
                &format!("unaligned {len}/{name}"),
                vec![0u8; len],
                bytecode,
                vec![ENTRY_PC],
            );
        }
    }
    let exit_overlap_len = (EXIT_PC - ENTRY_PC) as usize + 4;
    for len in [exit_overlap_len, exit_overlap_len + 4] {
        expect_reject_no_panic(
            &format!("oversized {len}/stop"),
            vec![0u8; len],
            &[0x00],
            vec![ENTRY_PC],
        );
        expect_reject_no_panic(
            &format!("oversized {len}/eof"),
            vec![0u8; len],
            &[],
            vec![ENTRY_PC],
        );
    }

    // Valid compiled images paired with degenerate publisher_pcs, truncated/extended bytes,
    // and unsupported opcodes at offset 0 and non-zero offsets.
    for (name, bytecode) in [
        ("eof", &[][..]),
        ("stop", &[0x00][..]),
        ("push1", &[0x60, 5][..]),
        ("mstore", &[0x52][..]),
        ("return", &[0xf3][..]),
    ] {
        let program = compile_evm_bytecode(bytecode).unwrap();
        let valid_bytes = program.machine_code().to_vec();
        let valid_pcs = program.termination_entry_pcs().to_vec();

        expect_reject_no_panic(
            &format!("{name}/empty pcs"),
            valid_bytes.clone(),
            bytecode,
            vec![],
        );
        if valid_pcs.len() > 1 {
            expect_reject_no_panic(
                &format!("{name}/short pcs by 1"),
                valid_bytes.clone(),
                bytecode,
                valid_pcs[..valid_pcs.len() - 1].to_vec(),
            );
            expect_reject_no_panic(
                &format!("{name}/single pc"),
                valid_bytes.clone(),
                bytecode,
                vec![valid_pcs[0]],
            );
        }
        let mut extra_pcs = valid_pcs.clone();
        extra_pcs.push(*valid_pcs.last().unwrap());
        expect_reject_no_panic(
            &format!("{name}/extra duplicate pc"),
            valid_bytes.clone(),
            bytecode,
            extra_pcs,
        );
        for bad_pc in [
            0u64,
            ENTRY_PC - 4,
            ENTRY_PC + 1,
            ENTRY_PC + 2,
            EXIT_PC,
            u64::MAX - 3,
            u64::MAX,
        ] {
            let mut mutated_pcs = valid_pcs.clone();
            mutated_pcs[0] = bad_pc;
            expect_reject_no_panic(
                &format!("{name}/bad pc0 {bad_pc:#x}"),
                valid_bytes.clone(),
                bytecode,
                mutated_pcs,
            );
            if valid_pcs.len() > 1 {
                let mut mutated_last = valid_pcs.clone();
                *mutated_last.last_mut().unwrap() = bad_pc;
                expect_reject_no_panic(
                    &format!("{name}/bad last pc {bad_pc:#x}"),
                    valid_bytes.clone(),
                    bytecode,
                    mutated_last,
                );
            }
        }
        expect_reject_no_panic(
            &format!("{name}/truncated image"),
            valid_bytes[..valid_bytes.len() - 4].to_vec(),
            bytecode,
            valid_pcs.clone(),
        );
        let mut extended = valid_bytes.clone();
        extended.extend_from_slice(&NOP.to_le_bytes());
        expect_reject_no_panic(
            &format!("{name}/extended image"),
            extended,
            bytecode,
            valid_pcs.clone(),
        );
    }

    let stop_program = compile_evm_bytecode(&[0x00]).unwrap();
    for unsupported in [&[0xfe][..], &[0x60, 0xfe, 0xfe][..], &[0x5f, 0x02][..]] {
        expect_reject_no_panic(
            &format!("unsupported {unsupported:02x?}"),
            stop_program.machine_code().to_vec(),
            unsupported,
            stop_program.termination_entry_pcs().to_vec(),
        );
    }

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
