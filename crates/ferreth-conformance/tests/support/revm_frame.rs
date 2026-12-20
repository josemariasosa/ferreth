use revm::{
    bytecode::Bytecode,
    context_interface::{
        cfg::GasParams,
        context::{SStoreResult, SelfDestructResult, StateLoad},
        host::{DummyHost, Host, LoadError},
        journaled_state::AccountInfoLoad,
    },
    interpreter::{
        CallInput, InputsImpl, Interpreter, InterpreterAction, InterpreterResult, SharedMemory,
        instruction_table,
        instructions::gas_table_spec,
        interpreter::{EthInterpreter, ExtBytecode},
    },
    primitives::{Address, B256, Bytes, Log, StorageKey, StorageValue, U256, hardfork::SpecId},
};

/// Explicit direct-frame inputs for Cancun REVM reference execution.
#[allow(dead_code)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CancunFrameInputs {
    pub caller: Address,
    pub origin: Address,
    pub call_value: U256,
    pub calldata: Bytes,
}

struct FrameHost {
    dummy: DummyHost,
    origin: Address,
}

impl FrameHost {
    fn new(spec: SpecId, origin: Address) -> Self {
        Self {
            dummy: DummyHost::new(spec),
            origin,
        }
    }
}

impl Host for FrameHost {
    fn basefee(&self) -> U256 {
        self.dummy.basefee()
    }
    fn blob_gasprice(&self) -> U256 {
        self.dummy.blob_gasprice()
    }
    fn gas_limit(&self) -> U256 {
        self.dummy.gas_limit()
    }
    fn gas_params(&self) -> &GasParams {
        self.dummy.gas_params()
    }
    fn is_amsterdam_eip8037_enabled(&self) -> bool {
        self.dummy.is_amsterdam_eip8037_enabled()
    }
    fn difficulty(&self) -> U256 {
        self.dummy.difficulty()
    }
    fn prevrandao(&self) -> Option<U256> {
        self.dummy.prevrandao()
    }
    fn block_number(&self) -> U256 {
        self.dummy.block_number()
    }
    fn timestamp(&self) -> U256 {
        self.dummy.timestamp()
    }
    fn beneficiary(&self) -> Address {
        self.dummy.beneficiary()
    }
    fn slot_num(&self) -> U256 {
        self.dummy.slot_num()
    }
    fn chain_id(&self) -> U256 {
        self.dummy.chain_id()
    }
    fn effective_gas_price(&self) -> U256 {
        self.dummy.effective_gas_price()
    }
    fn caller(&self) -> Address {
        self.origin
    }
    fn blob_hash(&self, number: usize) -> Option<U256> {
        self.dummy.blob_hash(number)
    }
    fn max_initcode_size(&self) -> usize {
        self.dummy.max_initcode_size()
    }
    fn block_hash(&mut self, number: u64) -> Option<B256> {
        self.dummy.block_hash(number)
    }
    fn selfdestruct(
        &mut self,
        address: Address,
        target: Address,
        skip_cold_load: bool,
    ) -> Result<StateLoad<SelfDestructResult>, LoadError> {
        self.dummy.selfdestruct(address, target, skip_cold_load)
    }
    fn log(&mut self, log: Log) {
        self.dummy.log(log);
    }
    fn tstore(&mut self, address: Address, key: StorageKey, value: StorageValue) {
        self.dummy.tstore(address, key, value);
    }
    fn tload(&mut self, address: Address, key: StorageKey) -> StorageValue {
        self.dummy.tload(address, key)
    }
    fn load_account_info_skip_cold_load(
        &mut self,
        address: Address,
        load_code: bool,
        skip_cold_load: bool,
    ) -> Result<AccountInfoLoad<'_>, LoadError> {
        self.dummy
            .load_account_info_skip_cold_load(address, load_code, skip_cold_load)
    }
    fn sstore_skip_cold_load(
        &mut self,
        address: Address,
        key: StorageKey,
        value: StorageValue,
        skip_cold_load: bool,
    ) -> Result<StateLoad<SStoreResult>, LoadError> {
        self.dummy
            .sstore_skip_cold_load(address, key, value, skip_cold_load)
    }
    fn sload_skip_cold_load(
        &mut self,
        address: Address,
        key: StorageKey,
        skip_cold_load: bool,
    ) -> Result<StateLoad<StorageValue>, LoadError> {
        self.dummy
            .sload_skip_cold_load(address, key, skip_cold_load)
    }
}

/// Run a Cancun frame directly and return the raw interpreter outcome.
/// The input stack is in EVM storage order (bottom to top).
#[allow(dead_code)]
pub fn run_cancun_frame(
    id: &str,
    code: &[u8],
    initial_stack: &[U256],
    limit: u64,
) -> Result<(Interpreter<EthInterpreter>, InterpreterResult), String> {
    run_cancun_frame_with_inputs(
        id,
        code,
        initial_stack,
        &CancunFrameInputs::default(),
        limit,
    )
}

/// Run a Cancun frame directly with explicit caller, origin, call value, and calldata.
/// The input stack is in EVM storage order (bottom to top).
#[allow(dead_code)]
pub fn run_cancun_frame_with_inputs(
    id: &str,
    code: &[u8],
    initial_stack: &[U256],
    inputs: &CancunFrameInputs,
    limit: u64,
) -> Result<(Interpreter<EthInterpreter>, InterpreterResult), String> {
    let spec = SpecId::CANCUN;
    let revm_inputs = InputsImpl {
        caller_address: inputs.caller,
        call_value: inputs.call_value,
        input: CallInput::Bytes(inputs.calldata.clone()),
        ..InputsImpl::default()
    };
    let mut interpreter = Interpreter::<EthInterpreter>::new(
        SharedMemory::new(),
        ExtBytecode::new(Bytecode::new_raw(Bytes::copy_from_slice(code))),
        revm_inputs,
        false,
        spec,
        limit,
    );
    for &word in initial_stack {
        if !interpreter.stack.push(word) {
            return Err(format!("{id} REVM stack seed overflow"));
        }
    }
    let mut host = FrameHost::new(spec, inputs.origin);
    let action = interpreter.run_plain(
        &instruction_table::<EthInterpreter, FrameHost>(),
        &gas_table_spec(spec),
        &mut host,
    );
    let InterpreterAction::Return(raw) = action else {
        return Err(format!("{id} {action:?}"));
    };
    Ok((interpreter, raw))
}
