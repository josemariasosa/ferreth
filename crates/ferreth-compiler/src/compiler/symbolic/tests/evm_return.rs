use super::*;
use crate::rv64::memory::EXIT_PC;

#[test]
fn return_final_image_rejects_mutations_in_every_fragment_and_publisher_word() {
    let program = compile_evm_bytecode(&[0xf3]).unwrap();
    let bytes = program.machine_code();
    let pcs = program.termination_entry_pcs();
    assert_eq!(program.instruction_limit(), 117);
    assert_eq!(pcs, [69, 78, 88, 98, 105].map(|word| ENTRY_PC + word * 4));
    assert_eq!(program.normal_termination_instructions(), 9);
    assert_eq!(program.exceptional_termination_instructions(), 20);
    for index in 0..bytes.len() / 4 {
        let mut mutant = bytes.to_vec();
        // Change an immediate or source register while keeping the instruction width.
        mutant[index * 4 + 2] ^= 0x10;
        assert!(
            VerifiedImage::new(mutant, [Fragment::Return].into_iter(), pcs.to_vec()).is_err(),
            "changed word {index}",
        );
    }
    // Mutate runtime capacity load offset (0xa8 -> 0xa0) and verify rejection.
    let mut wrong_capacity_offset = bytes.to_vec();
    let capacity_word = 56;
    let orig = u32::from_le_bytes(
        wrong_capacity_offset[capacity_word * 4..capacity_word * 4 + 4]
            .try_into()
            .unwrap(),
    );
    assert_eq!(orig >> 20, 0xa8);
    let bad = (orig & 0x000f_ffff) | (0xa0 << 20);
    wrong_capacity_offset[capacity_word * 4..capacity_word * 4 + 4]
        .copy_from_slice(&bad.to_le_bytes());
    assert!(VerifiedImage::new(
        wrong_capacity_offset,
        [Fragment::Return].into_iter(),
        pcs.to_vec()
    )
    .is_err());

    let mut reordered = bytes.to_vec();
    // Move the final NORMAL marker ahead of the reason store.
    let reason = 105 + 8;
    let status = 105 + 10;
    for byte in 0..4 {
        reordered.swap(reason * 4 + byte, status * 4 + byte);
    }
    assert!(VerifiedImage::new(reordered, [Fragment::Return].into_iter(), pcs.to_vec()).is_err());
}

#[test]
fn return_independent_verifier_rejects_coherent_guard_bypass_cycle_and_cross_fragment_entry() {
    for destination in ["guest_return_1_retire", "guest_return_1", "guest_push0_0"] {
        let mut fragments = lower(&[0x5f, 0xf3]).unwrap();
        let publishers = publisher_inventory(&fragments);
        let fragment = &mut fragments[1];
        let original = "guest_return_1_underflow";
        let site = fragment
            .local_transfers
            .iter_mut()
            .find(|site| site.site_word == 1)
            .unwrap();
        assert_eq!(site.target_symbol, original);
        site.target_symbol = destination.to_owned();
        fragment.source = fragment.source.replace(
            &format!("bltu s1, t2, {original}"),
            &format!("bltu s1, t2, {destination}"),
        );
        let source = emit(&fragments, &publishers);
        let image = assemble_image(&source).unwrap();
        let error = verified_program(&fragments, &publishers, source, image).unwrap_err();
        assert!(error.to_string().contains("targets"), "{error}");
    }
}

#[test]
fn return_reservation_limit_and_far_exception_route() {
    // 133 words per MSTORE, 19 per PUSH0, 12 per POP, 69 for RETURN and 58 for publishers:
    // 1969 * 133 + 1 * 19 + 10 * 12 + 69 + 58 = 262_143.
    let mut code = vec![0x52; 1969];
    code.push(0x5f);
    code.extend(std::iter::repeat_n(0x50, 10));
    code.push(0xf3);
    let program = compile_evm_bytecode(&code).unwrap();
    assert_eq!(program.instruction_limit(), 262_143);
    assert!(program.termination_entry_pcs()[3] - ENTRY_PC > 4094);
    let result = crate::orchestrator::execute_guest_evm_bytecode(&code, 0).unwrap();
    assert_eq!(result.instruction_metrics().opcode_body(), 6);
    assert_eq!(result.instruction_metrics().guest_termination(), 10);
    // 1968 * 133 + 3 * 19 + 18 * 12 + 69 + 58 = 262_144 (exact 1-word oversize).
    let mut code = vec![0x52; 1968];
    code.extend(std::iter::repeat_n(0x5f, 3));
    code.extend(std::iter::repeat_n(0x50, 18));
    code.push(0xf3);
    assert!(matches!(
        compile_evm_bytecode(&code),
        Err(CompileError::Layout(_))
    ));
}

#[test]
fn return_image_rejects_a_wrong_arithmetic_leaf_return() {
    let code = [0x01, 0xf3];
    let program = compile_evm_bytecode(&code).unwrap();
    let mut bytes = program.machine_code().to_vec();
    let leaf_return = 50 * 4;
    assert_eq!(
        &bytes[leaf_return..leaf_return + 4],
        &0x0000_8067_u32.to_le_bytes()
    );
    bytes[leaf_return..leaf_return + 4].copy_from_slice(&0x0040_8067_u32.to_le_bytes());
    let instructions = decode_detailed(&code).unwrap();
    assert!(VerifiedImage::new(
        bytes,
        instructions
            .iter()
            .map(|op| Fragment::from_decoded(op, &code).unwrap()),
        program.termination_entry_pcs().to_vec(),
    )
    .is_err());
}

#[test]
fn combined_image_rejects_illegal_transfers_but_accepts_publisher_sentinel() {
    let code = [
        0x60, 35, 0x60, 7, 0x01, 0x60, 1, 0x60, 2, 0x03, 0x52, 0x60, 65, 0x5f, 0xf3,
    ];
    let program = compile_evm_bytecode(&code).unwrap();
    let instructions = decode_detailed(&code).unwrap();
    let bytes = program.machine_code();
    let pcs = program.termination_entry_pcs();
    let verify = |bytes| {
        VerifiedImage::new(
            bytes,
            instructions
                .iter()
                .map(|op| Fragment::from_decoded(op, &code).unwrap()),
            pcs.to_vec(),
        )
    };
    assert!(verify(bytes.to_vec()).is_ok());
    let image_end = ENTRY_PC + bytes.len() as u64;
    assert!(image_end < EXIT_PC - 4);
    // Redirect the first PUSH's static-gas failure JAL before the image
    // or straight to the sentinel, bypassing terminal publication.
    let site = 5 * 4;
    assert_eq!(bytes[site] & 0x7f, 0x6f);
    for (name, site, word) in [
        ("body before image", site, 0xfe9f_f06f_u32), // jal zero, -24
        ("body premature sentinel", site, 0x7e9f_f06f), // jal zero, +1048552
    ] {
        let mut mutant = bytes.to_vec();
        mutant[site..site + 4].copy_from_slice(&word.to_le_bytes());
        assert!(verify(mutant).is_err(), "{name}");
    }

    // Each approved publisher loads t1 with the metadata base and transfers
    // to EXIT_PC = metadata base - 4, outside the executable image.
    for end in pcs.iter().copied().skip(1).chain([image_end]) {
        let site = (end - ENTRY_PC - 4) as usize;
        assert_eq!(&bytes[site..site + 4], &0xffc3_0067_u32.to_le_bytes());
        for word in [0x0003_0067_u32, 0xff83_0067] {
            // jalr zero, 0(t1) or -8(t1): either neighbor of EXIT_PC.
            let mut mutant = bytes.to_vec();
            mutant[site..site + 4].copy_from_slice(&word.to_le_bytes());
            assert!(verify(mutant).is_err(), "publisher exit at {site:#x}");
        }
    }
}
