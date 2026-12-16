use alloy_primitives::U256;
use ferreth_compiler::{
    compiler::compile_evm_bytecode, orchestrator::execute_guest_evm_bytecode_with_initial_stack,
    rv64::guest::GuestExecutionStatus,
};

#[test]
fn mstore_static_depth_and_full_width_precedence() {
    let invalid = U256::from(1) << 64;
    for (stack, gas, code) in [
        (vec![], 2, 3),
        (vec![], 3, 2),
        (vec![invalid], 2, 3),
        (vec![invalid], 3, 2),
        (vec![U256::from(42), invalid], 2, 3),
        (vec![U256::from(42), invalid], 3, 3),
    ] {
        let result = execute_guest_evm_bytecode_with_initial_stack(&[0x52], &stack, gas).unwrap();
        let guest = result.guest_result();
        assert_eq!(guest.status(), GuestExecutionStatus::GuestException);
        assert_eq!(guest.exception_code(), code);
        assert_eq!(guest.remaining_gas(), 0);
        assert_eq!(guest.stack(), stack);
    }
}

#[test]
fn mstore_equality_and_continuation() {
    let program = [0x60, 42, 0x5f, 0x52, 0x5a, 0x00, 0xf3];
    compile_evm_bytecode(&program).unwrap();
    let result = execute_guest_evm_bytecode_with_initial_stack(&program, &[], 14).unwrap();
    let guest = result.guest_result();
    assert_eq!(guest.status(), GuestExecutionStatus::Normal);
    assert_eq!(guest.remaining_gas(), 1);
    assert_eq!(guest.stack(), &[U256::from(1)]);
}

#[test]
fn mstore_cli_reports_capacity_as_a_host_error() {
    use ferreth_compiler::rv64::memory::UNASSIGNED_REGION;
    use std::process::Command;

    let offset = UNASSIGNED_REGION.size() - 31;
    let code = format!("600163{offset:08x}52");
    let output = Command::new(env!("CARGO_BIN_EXE_ferreth-compiler"))
        .args(["execute", "--bytecode", &code, "--show-rv64"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let available = UNASSIGNED_REGION.size() / 32;
    assert!(String::from_utf8(output.stderr).unwrap().contains(&format!(
        "requested {} EVM memory words with {available} available",
        available + 1
    )));
}
