use std::collections::BTreeSet;

use revm::{
    Context, DatabaseRef, InspectCommitEvm, InspectEvm, Inspector, MainBuilder, MainContext,
    bytecode::OpCode,
    context::TxEnv,
    context_interface::{
        cfg::GasParams,
        result::{ExecutionResult, Output},
    },
    database::InMemoryDB,
    interpreter::{Interpreter, interpreter_types::Jumps},
    primitives::{Address, U256, hardfork::SpecId, hex, keccak256},
};

const PROFILE_D: &str = include_str!("../../../research/erc20/captures/D/ferrum-token.json");
const DEPLOYER: Address = Address::new([0x11; 20]);
const GAS_LIMIT: u64 = 1_000_000;
const FORK: SpecId = SpecId::CANCUN;

fn captured_bytecode(section: &str) -> Vec<u8> {
    // The checked-in fixture places the hex bytecode first in each object.
    let section_header = format!("  \"{section}\": {{\n    \"bytecode\": \"");
    let (_, tail) = PROFILE_D
        .split_once(&section_header)
        .expect("fixture section");
    let (bytecode, _) = tail.split_once('"').expect("fixture bytecode");
    hex::decode(bytecode).expect("fixture hex")
}

#[derive(Default)]
struct FerrumTokenTrace {
    steps: Vec<(usize, u8)>,
    entry_gas: Option<u64>,
    remaining_after_last_opcode: u64,
}

impl<CTX> Inspector<CTX> for FerrumTokenTrace {
    fn initialize_interp(&mut self, interpreter: &mut Interpreter, _: &mut CTX) {
        assert!(
            self.entry_gas
                .replace(interpreter.gas.remaining())
                .is_none()
        );
    }

    fn step(&mut self, interpreter: &mut Interpreter, _: &mut CTX) {
        self.steps
            .push((interpreter.bytecode.pc(), interpreter.bytecode.opcode()));
    }

    fn step_end(&mut self, interpreter: &mut Interpreter, _: &mut CTX) {
        self.remaining_after_last_opcode = interpreter.gas.remaining();
    }
}

impl FerrumTokenTrace {
    fn report(&self, label: &str, code: &[u8], result: &ExecutionResult, code_deposit: u64) {
        assert_eq!(self.steps.first().map(|&(pc, _)| pc), Some(0));
        assert_eq!(
            self.steps.last().map(|&(_, op)| op),
            Some(OpCode::RETURN.get())
        );
        for &(pc, opcode) in &self.steps {
            assert_eq!(code.get(pc), Some(&opcode), "{label} PC {pc}");
        }

        let entry = self.entry_gas.expect("interpreter frame");
        let remaining = self.remaining_after_last_opcode;
        let frame_used = entry - remaining;
        let intrinsic = GAS_LIMIT - entry;
        let gross = result.gas().total_gas_spent();
        let charged = result.tx_gas_used();
        let refund = result.gas().final_refunded();
        assert_eq!(gross, intrinsic + frame_used + code_deposit);
        assert_eq!(charged, gross - refund);
        println!(
            "{label} frame gas: entry={entry} remaining_after_return={remaining} used={frame_used}"
        );
        println!(
            "{label} transaction gas: intrinsic={intrinsic} code_deposit={code_deposit} \
             gross={gross} refund={refund} charged={charged}"
        );

        let opcodes: BTreeSet<_> = self
            .steps
            .iter()
            .map(|&(_, opcode)| OpCode::new(opcode).expect("known opcode").as_str())
            .collect();
        println!("{label} opcodes ({} steps): {opcodes:?}", self.steps.len());
        let steps: Vec<_> = self
            .steps
            .iter()
            .map(|&(pc, opcode)| format!("{pc}:{opcode:02x}"))
            .collect();
        println!(
            "{label} trace (decimal byte PC:hex opcode): {}",
            steps.join(" ")
        );
    }
}

#[test]
fn profile_d_deploys_and_reads_the_mint_in_cancun() {
    let creation = captured_bytecode("creation");
    let runtime = captured_bytecode("runtime");
    let expected_balance = U256::from(10u128.pow(24)).to_be_bytes::<32>();
    let mut evm = Context::mainnet()
        .with_db(InMemoryDB::default())
        .modify_cfg_chained(|cfg| cfg.spec = FORK)
        .build_mainnet_with_inspector(FerrumTokenTrace::default());

    let deploy = TxEnv::builder()
        .caller(DEPLOYER)
        .create()
        .data(creation.clone().into())
        .value(U256::ZERO)
        .gas_limit(GAS_LIMIT)
        .gas_price(0)
        .nonce(0)
        .chain_id(None)
        .build()
        .expect("creation transaction");
    let deployment = evm.inspect_tx_commit(deploy).expect("deploy FerrumToken");
    let ExecutionResult::Success {
        output: Output::Create(returned, Some(token)),
        logs,
        ..
    } = &deployment
    else {
        panic!("expected successful creation, got {deployment:?}");
    };
    assert_eq!(returned.as_ref(), runtime);

    let database = &evm.ctx.journaled_state.database;
    let account = database
        .basic_ref(*token)
        .unwrap()
        .expect("installed account");
    let code = database.code_by_hash_ref(account.code_hash).unwrap();
    assert_eq!(code.original_byte_slice(), runtime);

    let [mint] = logs.as_slice() else {
        panic!("expected one mint event, got {logs:?}");
    };
    assert_eq!(mint.address, *token);
    assert_eq!(
        mint.data.topics(),
        [
            keccak256("Transfer(address,address,uint256)"),
            Address::ZERO.into_word(),
            DEPLOYER.into_word(),
        ]
    );
    assert_eq!(mint.data.data.as_ref(), expected_balance);
    let code_deposit = GasParams::new_spec(FORK).code_deposit_cost(runtime.len());
    evm.inspector
        .report("constructor", &creation, &deployment, code_deposit);

    let mut calldata = hex::decode("70a08231").expect("balanceOf selector");
    calldata.extend_from_slice(DEPLOYER.into_word().as_slice());
    let read = TxEnv::builder()
        .caller(DEPLOYER)
        .call(*token)
        .data(calldata.into())
        .value(U256::ZERO)
        .gas_limit(GAS_LIMIT)
        .gas_price(0)
        .nonce(1)
        .chain_id(None)
        .build()
        .expect("balanceOf transaction");
    let balance = evm
        .inspect(read, FerrumTokenTrace::default())
        .expect("read committed balance")
        .result;
    let ExecutionResult::Success {
        output: Output::Call(returned),
        logs,
        ..
    } = &balance
    else {
        panic!("expected successful balanceOf, got {balance:?}");
    };
    assert_eq!(returned.as_ref(), expected_balance);
    assert!(logs.is_empty());
    evm.inspector.report("balanceOf", &runtime, &balance, 0);
}
