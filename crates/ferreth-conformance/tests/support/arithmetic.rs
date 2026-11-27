use ferreth_compiler::execution::random_u256;

pub fn next_program_random(state: &mut u64) -> u64 {
    random_u256(state).as_limbs()[0]
}
