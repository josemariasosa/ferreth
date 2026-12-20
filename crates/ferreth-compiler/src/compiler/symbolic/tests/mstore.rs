use super::*;
use crate::compiler::compile_evm_bytecode;

#[test]
fn mstore_rejects_coherent_guard_bypass_and_repeating_cycle() {
    for (original, destination) in [
        ("guest_mstore_0_underflow", "guest_mstore_0_effects"),
        ("guest_mstore_0_underflow", "guest_mstore_0"),
    ] {
        let mut fragments = lower(&[0x52]).unwrap();
        let publishers = publisher_inventory(&fragments);
        let fragment = &mut fragments[0];
        let site = fragment
            .local_transfers
            .iter_mut()
            .find(|site| site.site_word == 9)
            .unwrap();
        assert_eq!(site.target_symbol, original);
        site.target_symbol = destination.to_owned();
        fragment.source = fragment.source.replace(
            &format!("bltu s1, t2, {original}"),
            &format!("bltu s1, t2, {destination}"),
        );
        let source = emit(&fragments, &publishers);
        let image = assemble_image(&source).unwrap();
        assert!(verified_program(&fragments, &publishers, source, image)
            .unwrap_err()
            .to_string()
            .contains("targets"));
    }
}

#[test]
fn mstore_at_reservation_limit_and_first_oversize_layout() {
    // 133 words per MSTORE, 19 per PUSH0, 12 per POP and 46 for publishers:
    // 1969 * 133 + 4 * 19 + 12 * 12 + 46 = 262_143.
    let mut code = vec![0x52; 1969];
    code.extend(std::iter::repeat_n(0x5f, 4));
    code.extend(std::iter::repeat_n(0x50, 12));
    let program = compile_evm_bytecode(&code).unwrap();
    assert_eq!(program.instruction_limit(), 262_143);
    let oog = program.termination_entry_pcs()[3];
    assert!(oog - ENTRY_PC > 4094);
    let observed = crate::orchestrator::execute_guest_evm_bytecode(&code, 0).unwrap();
    assert_eq!(observed.instruction_metrics().opcode_body(), 6);
    assert_eq!(observed.instruction_metrics().guest_termination(), 10);
    code.push(0);
    assert!(matches!(
        compile_evm_bytecode(&code),
        Err(CompileError::Layout(_))
    ));
}
