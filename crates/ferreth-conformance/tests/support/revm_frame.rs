use revm::{
    bytecode::Bytecode,
    context_interface::host::DummyHost,
    interpreter::{
        InputsImpl, Interpreter, InterpreterAction, InterpreterResult, SharedMemory,
        instruction_table,
        instructions::gas_table_spec,
        interpreter::{EthInterpreter, ExtBytecode},
    },
    primitives::{Bytes, U256, hardfork::SpecId},
};

/// Run a Cancun frame directly and return the raw interpreter outcome.
/// The input stack is in EVM storage order (bottom to top).
pub fn run_cancun_frame(
    id: &str,
    code: &[u8],
    initial_stack: &[U256],
    limit: u64,
) -> (Interpreter<EthInterpreter>, InterpreterResult) {
    let spec = SpecId::CANCUN;
    let mut interpreter = Interpreter::<EthInterpreter>::new(
        SharedMemory::new(),
        ExtBytecode::new(Bytecode::new_raw(Bytes::copy_from_slice(code))),
        InputsImpl::default(),
        false,
        spec,
        limit,
    );
    for &word in initial_stack {
        assert!(
            interpreter.stack.push(word),
            "{id} REVM stack seed overflow"
        );
    }
    let action = interpreter.run_plain(
        &instruction_table::<EthInterpreter, DummyHost>(),
        &gas_table_spec(spec),
        &mut DummyHost::new(spec),
    );
    let InterpreterAction::Return(raw) = action else {
        panic!("{id} {action:?}")
    };
    (interpreter, raw)
}
