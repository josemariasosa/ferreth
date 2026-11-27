use std::collections::BTreeSet;

use ferreth_compiler::{
    orchestrator::execute_guest_evm_bytecode,
    rv64::{
        guest::GuestExecutionStatus,
        memory::{EVM_STACK_REGION, EVM_WORD_SIZE},
    },
};
use revm::{
    interpreter::{InstructionResult, interpreter_types::Jumps},
    primitives::U256,
};

#[path = "support/revm_frame.rs"]
mod revm_frame;
use revm_frame::run_cancun_frame;

struct RawReference<'a> {
    result: InstructionResult,
    remaining: u64,
    stack: &'a [u64],
}

#[derive(Debug, PartialEq, Eq)]
enum FrameOutcome<'a> {
    Normal(&'a [u64]),
    Exceptional,
}

struct SettledFrame<'a> {
    outcome: FrameOutcome<'a>,
    remaining: u64,
    gross_used: u64,
}

fn check(id: &str, code: &[u8], limit: u64, reference: RawReference<'_>, frame: SettledFrame<'_>) {
    let (interpreter, raw) =
        run_cancun_frame(id, code, &[], limit).unwrap_or_else(|error| panic!("{error}"));
    let stack = interpreter.stack.data();
    eprintln!(
        "{id} REVM {:?}, remaining={}, used={}, stack={}, pc={}",
        raw.result,
        raw.gas.remaining(),
        limit - raw.gas.remaining(),
        diagnostic_stack(stack),
        interpreter.bytecode.pc()
    );

    assert_eq!(raw.result, reference.result, "{id} raw REVM result");
    assert_eq!(
        raw.gas.remaining(),
        reference.remaining,
        "{id} raw REVM remaining"
    );
    assert_eq!(*stack, words(reference.stack), "{id} raw REVM stack");

    // The pinned handler spends all remaining regular gas for exceptional
    // halts. This settlement is source-derived for V22. run_plain stops
    // before the handler, so preserve its raw observations above.
    let settled = match raw.result {
        InstructionResult::Stop => {
            let FrameOutcome::Normal(expected) = frame.outcome else {
                panic!("{id} expected exceptional reference termination")
            };
            assert_eq!(*stack, words(expected), "{id} successful REVM stack");
            raw.gas.remaining()
        }
        result if result.is_halt() => {
            assert_eq!(
                frame.outcome,
                FrameOutcome::Exceptional,
                "{id} reference outcome"
            );
            0
        }
        result => panic!("{id} unsupported reference termination {result:?}"),
    };
    assert_eq!(settled, frame.remaining, "{id} settled REVM remaining");
    assert_eq!(
        limit - settled,
        frame.gross_used,
        "{id} settled REVM gross used"
    );

    let execution = execute_guest_evm_bytecode(code, limit).unwrap_or_else(|e| panic!("{id} {e}"));
    let guest = execution.guest_result();
    eprintln!(
        "{id} Ferreth {:?}, code={}, remaining={}, used={}, stack={}",
        guest.status(),
        guest.exception_code(),
        guest.remaining_gas(),
        guest.gas_used(),
        diagnostic_stack(guest.stack())
    );
    match frame.outcome {
        FrameOutcome::Normal(expected) => {
            assert_eq!(guest.status(), GuestExecutionStatus::Normal, "{id}");
            assert_eq!(guest.stack(), words(expected), "{id}");
            assert_eq!(guest.exception_code(), 0, "{id}");
            assert_eq!(
                guest.final_s1(),
                EVM_STACK_REGION.start() + expected.len() as u64 * EVM_WORD_SIZE,
                "{id}"
            );
        }
        FrameOutcome::Exceptional => {
            assert_eq!(guest.status(), GuestExecutionStatus::GuestException, "{id}");
        }
    }
    assert_eq!(
        guest.remaining_gas(),
        frame.remaining,
        "{id} published remaining gas"
    );
    assert_eq!(guest.gas_limit(), limit, "{id}");
    assert_eq!(guest.gas_used(), frame.gross_used, "{id}");
}

fn words(values: &[u64]) -> Vec<U256> {
    values.iter().copied().map(U256::from).collect()
}

fn diagnostic_stack(stack: &[U256]) -> String {
    if stack.len() == 1024 && stack.iter().all(|&value| value == U256::from(1)) {
        "1024 ones".to_owned()
    } else {
        format!("{stack:?}")
    }
}

macro_rules! vectors {
    ($( $test:ident, $id:literal, $code:expr, $limit:literal;
     $raw_result:ident, $raw_remaining:literal, $raw_stack:expr;
     $outcome:expr, $settled:literal, $gross:literal; )+) => {
        #[test]
        fn every_corpus_id_runs_once() {
            let ids = [$($id),+];
            let expected: BTreeSet<_> = (1..=37).map(|number| format!("V{number:02}")).collect();
            let mut actual = BTreeSet::new();
            let mut duplicates = BTreeSet::new();
            for id in ids {
                if !actual.insert(id.to_owned()) {
                    duplicates.insert(id);
                }
            }
            let missing: Vec<_> = expected.difference(&actual).collect();
            let unexpected: Vec<_> = actual.difference(&expected).collect();
            assert!(
                ids.len() == expected.len()
                    && missing.is_empty()
                    && duplicates.is_empty()
                    && unexpected.is_empty(),
                "portable corpus has {} rows (expected {}); missing {missing:?}, duplicates {duplicates:?}, unexpected {unexpected:?}",
                ids.len(),
                expected.len(),
            );
        }

        $(
        #[test]
        fn $test() {
            check(
                $id,
                $code,
                $limit,
                RawReference {
                    result: InstructionResult::$raw_result,
                    remaining: $raw_remaining,
                    stack: $raw_stack,
                },
                SettledFrame {
                    outcome: $outcome,
                    remaining: $settled,
                    gross_used: $gross,
                },
            );
        }
    )+};
}

use FrameOutcome::{Exceptional, Normal};

include!("support/adr002_vectors.rs");
