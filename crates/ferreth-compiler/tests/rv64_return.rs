use ferreth_compiler::{decode, orchestrator::execute_guest_evm_bytecode};

#[test]
fn return_cuts_execution_decode_at_opcode_boundary() {
    assert_eq!(decode(&[0x60, 0xf3, 0xf3, 0xfe]).unwrap().len(), 2);
}

#[test]
fn return_expands_and_copies_exact_bytes() {
    let result = execute_guest_evm_bytecode(&[0x60, 32, 0x5f, 0xf3], 8).unwrap();
    assert_eq!(result.guest_result().remaining_gas(), 0);
    assert!(result.guest_result().stack().is_empty());
    assert_eq!(result.guest_result().return_data(), &[0; 32]);
}

#[test]
fn empty_return_ignores_full_width_offset_and_retires_both_words() {
    use alloy_primitives::U256;
    use ferreth_compiler::{
        orchestrator::execute_guest_evm_bytecode_with_initial_stack,
        rv64::guest::GuestSuccessReason,
    };
    let prefix = U256::from(42);
    let result =
        execute_guest_evm_bytecode_with_initial_stack(&[0xf3], &[prefix, U256::ZERO, U256::MAX], 0)
            .unwrap();
    let guest = result.guest_result();
    assert_eq!(guest.stack(), &[prefix]);
    assert_eq!(guest.remaining_gas(), 0);
    assert_eq!(guest.success_reason(), Some(GuestSuccessReason::Return));
    assert_eq!(guest.return_data(), &[] as &[u8]);
}

#[test]
fn return_cli_reports_owned_bytes_and_distinguishes_each_terminal_class() {
    use std::process::Command;
    let run = |hex, budget: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_ferreth-compiler"))
            .args(["execute", "--bytecode", hex])
            .args(budget)
            .output()
            .unwrap();
        (
            output.status.success(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        )
    };
    let (success, stdout, stderr) = run("602a5f5260205ff3", &["--gas", "16", "--show-rv64"]);
    assert!(success && stderr.is_empty());
    assert!(stdout.contains("Success reason: Return\n"));
    assert!(stdout.contains(&format!("Return data: 0x{}2a\n", "00".repeat(31))));
    assert!(stdout.contains("Dynamic RV64 instruction breakdown: "));
    let (success, stdout, _) = run("5f5ff3fe", &[]);
    assert!(success);
    assert!(stdout.contains("Success reason: Return\nReturn data: 0x\n"));
    assert!(stdout.contains(&format!("Initial frame gas: {}\n", u64::MAX)));
    for hex in ["00", ""] {
        let (success, stdout, _) = run(hex, &["--gas", "0"]);
        assert!(success && stdout.contains("Success reason: Stop\n"));
        assert!(!stdout.contains("Return data:"));
    }
    let (success, stdout, _) = run("f3", &["--gas", "0"]);
    assert!(success && stdout.contains("Guest exception: StackUnderflow (2)"));
    assert!(!stdout.contains("Success reason:") && !stdout.contains("Return data:"));
    let (success, stdout, stderr) = run("60016502d413cc6fdff3", &[]);
    assert!(!success && stdout.is_empty());
    assert!(stderr.contains("guest requested 97184015231 EVM memory words"));
}
