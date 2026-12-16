use super::*;

#[test]
fn return_final_image_rejects_mutations_in_every_fragment_and_publisher_word() {
    for window in [64, 65, UNASSIGNED_REGION.size()] {
        let program = compile_for_window(&[0xf3], window).unwrap();
        let bytes = program.machine_code();
        let pcs = program.termination_entry_pcs();
        assert_eq!(program.instruction_limit(), 121);
        assert_eq!(pcs, [73, 82, 92, 102, 109].map(|word| ENTRY_PC + word * 4));
        assert_eq!(program.normal_termination_instructions(), 9);
        assert_eq!(program.exceptional_termination_instructions(), 20);
        for index in 0..bytes.len() / 4 {
            let mut mutant = bytes.to_vec();
            // Change an immediate or source register while keeping the instruction width.
            mutant[index * 4 + 2] ^= 0x10;
            assert!(
                VerifiedImage::new(mutant, [Fragment::Return].into_iter(), pcs.to_vec(), window)
                    .is_err(),
                "window {window}, changed word {index}",
            );
        }
        let mut reordered = bytes.to_vec();
        // Move the final NORMAL marker ahead of the reason store.
        let reason = 109 + 8;
        let status = 109 + 10;
        for byte in 0..4 {
            reordered.swap(reason * 4 + byte, status * 4 + byte);
        }
        assert!(VerifiedImage::new(
            reordered,
            [Fragment::Return].into_iter(),
            pcs.to_vec(),
            window
        )
        .is_err());
    }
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
    // 137 words per MSTORE, 19 per PUSH0, 73 for RETURN and 58 for publishers.
    let mut code = vec![0x52; 1796];
    code.extend(std::iter::repeat_n(0x5f, 840));
    code.push(0xf3);
    let program = compile_evm_bytecode(&code).unwrap();
    assert_eq!(program.instruction_limit(), 262_143);
    assert!(program.termination_entry_pcs()[3] - ENTRY_PC > 4094);
    let result = crate::orchestrator::execute_guest_evm_bytecode(&code, 0).unwrap();
    assert_eq!(result.instruction_metrics().opcode_body(), 6);
    assert_eq!(result.instruction_metrics().guest_termination(), 10);
    // Five more stores and 36 fewer pushes add exactly one word.
    let mut code = vec![0x52; 1801];
    code.extend(std::iter::repeat_n(0x5f, 804));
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
            .map(|op| Fragment::from_decoded(op, &code)),
        program.termination_entry_pcs().to_vec(),
        UNASSIGNED_REGION.size(),
    )
    .is_err());
}
