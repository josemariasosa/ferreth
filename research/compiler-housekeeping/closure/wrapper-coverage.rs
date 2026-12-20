use alloy_primitives::U256;
use ferreth_compiler::orchestrator::{
    execute_guest_add_with_initial_stack, execute_guest_dup1_with_initial_stack,
    execute_guest_pop_with_initial_stack, execute_guest_push1, execute_guest_sub_with_initial_stack,
    OrchestratorError, OrchestratorResult,
};

fn record(name: &str, input: usize, result: Result<OrchestratorResult, OrchestratorError>) {
    match result {
        Ok(result) => println!("{name}\t{input}\t{result:?}"),
        Err(error) => println!("{name}\t{input}\t{error:?}\t{error}"),
    }
}

fn main() {
    for immediate in [0, 5, 255] {
        record("push1", usize::from(immediate), execute_guest_push1(immediate));
    }
    for depth in [0, 1, 2, 1024, 1025] {
        let stack: Vec<_> = (1..=depth).map(U256::from).collect();
        record("add", depth, execute_guest_add_with_initial_stack(&stack));
        record("sub", depth, execute_guest_sub_with_initial_stack(&stack));
        record("pop", depth, execute_guest_pop_with_initial_stack(&stack));
        record("dup1", depth, execute_guest_dup1_with_initial_stack(&stack));
    }
}
