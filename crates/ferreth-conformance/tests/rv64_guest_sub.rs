use ferreth_compiler::{
    orchestrator::execute_guest_evm_bytecode_with_initial_stack, rv64::guest::GuestExecutionStatus,
};
use revm::{interpreter::InstructionResult, primitives::U256};

#[path = "support/revm_frame.rs"]
mod revm_frame;
use revm_frame::run_cancun_frame;

#[test]
fn sub_uses_evm_top_first_order_confirmed_by_revm() {
    let code = [0x03];
    let budget = 4;
    for (operands, expected) in [
        ([5, 3], U256::MAX - U256::from(1)),
        ([3, 5], U256::from(2)),
        ([5, 5], U256::ZERO),
    ] {
        let initial_stack = operands.map(U256::from);
        let label = format!("SUB with bottom-to-top stack {operands:?}");
        let (reference, raw) = run_cancun_frame(&label, &code, &initial_stack, budget).unwrap();
        assert_eq!(raw.result, InstructionResult::Stop, "{label}");
        assert_eq!(raw.gas.remaining(), 1, "{label}");
        assert_eq!(reference.stack.data(), &[expected], "{label}");

        let execution =
            execute_guest_evm_bytecode_with_initial_stack(&code, &initial_stack, budget).unwrap();
        let guest = execution.guest_result();
        assert_eq!(guest.status(), GuestExecutionStatus::Normal, "{label}");
        assert_eq!(guest.exception_code(), 0, "{label}");
        assert_eq!(guest.stack(), reference.stack.data(), "{label}");
        assert_eq!(guest.gas_limit(), budget, "{label}");
        assert_eq!(guest.remaining_gas(), raw.gas.remaining(), "{label}");
        assert_eq!(guest.gas_used(), 3, "{label}");
    }
}
