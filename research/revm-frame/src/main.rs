use std::env;

use revm::bytecode::Bytecode;
use revm::context_interface::{
    cfg::GasParams,
    context::{SStoreResult, SelfDestructResult, StateLoad},
    host::{DummyHost, Host, LoadError},
    journaled_state::AccountInfoLoad,
};
use revm::interpreter::{
    CallInput, InputsImpl, Interpreter, InterpreterAction, SharedMemory, instruction_table,
    instructions::gas_table_spec,
    interpreter::{EthInterpreter, ExtBytecode},
    interpreter_types::Jumps,
};
use revm::primitives::{
    Address, B256, Bytes, Log, StorageKey, StorageValue, U256, hardfork::SpecId, hex,
};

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

fn parse_hex_bytes(raw: &str, label: &str) -> Result<Vec<u8>, String> {
    let stripped = raw.strip_prefix("0x").unwrap_or(raw);
    if !stripped.is_ascii()
        || !stripped.bytes().all(|b| b.is_ascii_hexdigit())
        || !stripped.len().is_multiple_of(2)
    {
        return Err(format!("Invalid hexadecimal {label}"));
    }
    (0..stripped.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&stripped[i..i + 2], 16))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| format!("Invalid hexadecimal {label}"))
}

fn parse_address(raw: &str, label: &str) -> Result<Address, String> {
    let bytes = parse_hex_bytes(raw, label)?;
    let array: [u8; 20] = bytes
        .try_into()
        .map_err(|_| format!("{label} must be exactly 20 bytes"))?;
    Ok(Address::from(array))
}

fn parse_u256(raw: &str, label: &str) -> Result<U256, String> {
    if let Some(hex_str) = raw.strip_prefix("0x") {
        U256::from_str_radix(hex_str, 16).map_err(|_| format!("Invalid {label}"))
    } else {
        U256::from_str_radix(raw, 10).map_err(|_| format!("Invalid {label}"))
    }
}

fn main() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut code = None;
    let mut gas = None;
    let mut caller = None;
    let mut origin = None;
    let mut call_value = None;
    let mut calldata = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--code" => {
                code = Some(args.next().ok_or("Missing bytecode")?);
            }
            "--gas" => {
                gas = Some(
                    args.next()
                        .ok_or("Missing gas")?
                        .parse::<u64>()
                        .map_err(|_| "Invalid gas")?,
                );
            }
            "--caller" => {
                let raw = args.next().ok_or("Missing caller")?;
                caller = Some(parse_address(&raw, "caller")?);
            }
            "--origin" => {
                let raw = args.next().ok_or("Missing origin")?;
                origin = Some(parse_address(&raw, "origin")?);
            }
            "--callvalue" => {
                let raw = args.next().ok_or("Missing callvalue")?;
                call_value = Some(parse_u256(&raw, "callvalue")?);
            }
            "--calldata" => {
                let raw = args.next().ok_or("Missing calldata")?;
                calldata = Some(parse_hex_bytes(&raw, "calldata")?);
            }
            _ => return Err(format!("Unknown argument: {arg}")),
        }
    }

    let code = code.ok_or("Required argument: --code")?;
    let initial_gas = gas.ok_or("Required argument: --gas")?;
    let code_hex = code.strip_prefix("0x").unwrap_or(&code);
    let raw_code = parse_hex_bytes(&code, "bytecode")?;

    let has_frame_inputs =
        caller.is_some() || origin.is_some() || call_value.is_some() || calldata.is_some();
    let caller_addr = caller.unwrap_or(Address::ZERO);
    let origin_addr = origin.unwrap_or(Address::ZERO);
    let value = call_value.unwrap_or(U256::ZERO);
    let data = Bytes::from(calldata.unwrap_or_default());

    let spec = SpecId::CANCUN;
    let bytecode = Bytecode::new_raw(Bytes::from(raw_code));
    let inputs = InputsImpl {
        caller_address: caller_addr,
        call_value: value,
        input: CallInput::Bytes(data.clone()),
        ..InputsImpl::default()
    };

    let mut interpreter = Interpreter::<EthInterpreter>::new(
        SharedMemory::new(),
        ExtBytecode::new(bytecode),
        inputs,
        false,
        spec,
        initial_gas,
    );

    let instructions = instruction_table::<EthInterpreter, FrameHost>();
    let gas_table = gas_table_spec(spec);
    let mut host = FrameHost::new(spec, origin_addr);

    let action = interpreter.run_plain(&instructions, &gas_table, &mut host);

    match action {
        InterpreterAction::Return(result) => {
            let remaining_gas = result.gas.remaining();
            let success = result.is_ok();

            println!("Bytecode: {code_hex}");
            println!("Initial Msg gas: {initial_gas}");
            println!("Raw remaining gas: {remaining_gas}");
            println!("Raw gas consumed: {}", initial_gas - remaining_gas);
            println!("Stack: {:?}", interpreter.stack.data());
            println!("PC: {}", interpreter.bytecode.pc());
            println!("Success: {success}");
            println!("Result: {:?}", result.result);

            if success {
                println!("Error: None");
            } else {
                println!("Error: {:?}", result.result);
            }

            if has_frame_inputs {
                println!("Caller: {caller_addr:#x}");
                println!("Origin: {origin_addr:#x}");
                println!("Call value: {value}");
                println!("Calldata length: {}", data.len());
                println!("Active memory bytes: {}", interpreter.memory.len());
                println!("Output: 0x{}", hex::encode(&result.output));
            }
        }
        other => {
            return Err(format!("Unsupported interpreter action: {other:?}"));
        }
    }

    Ok(())
}
