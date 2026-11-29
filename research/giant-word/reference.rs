use crate::revm_frame::run_cancun_frame;
use revm::{
    interpreter::{InstructionResult, interpreter_types::Jumps},
    primitives::U256,
};

pub const IMMEDIATE: [u8; 32] = [
    0xab, 0x00, 0x7f, 0x80, 0x01, 0x03, 0x50, 0x5a, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x00, 0x7f, 0xff, 0xf8, 0x00, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef,
];

#[derive(Clone, Copy)]
enum Outcome {
    Normal(u64),
    Oog,
    Overflow,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn check(id: &str, code: &[u8], depth: usize, budget: u64, outcome: Outcome, suffix: &[U256]) {
    // Distinct values in every seed slot. The table uses an exact seed prefix
    // reference instead of repeating up to 1024 words in each reported row.
    let seed: Vec<_> = (1..=depth).map(U256::from).collect();
    let (interpreter, raw) = run_cancun_frame(id, code, &seed, budget).unwrap();
    let stack = interpreter.stack.data().as_slice();
    let (class, settled) = match outcome {
        Outcome::Normal(used) => (InstructionResult::Stop, budget - used),
        Outcome::Oog => (InstructionResult::OutOfGas, 0),
        Outcome::Overflow => (InstructionResult::StackOverflow, 0),
    };
    assert_eq!(raw.result, class, "{id}");
    assert_eq!(raw.gas.limit(), budget);
    assert_eq!(stack.len(), depth + suffix.len(), "{id}");
    assert_eq!(&stack[..depth], seed, "{id}");
    assert_eq!(&stack[depth..], suffix, "{id}");
    // Exceptional frame settlement is derived. Keep the raw gas fields.
    if matches!(outcome, Outcome::Normal(_)) {
        assert_eq!(raw.gas.remaining(), settled, "{id}");
    }
    let suffix_text = stack[depth..]
        .iter()
        .map(|word| format!("{word:064x}"))
        .collect::<Vec<_>>()
        .join(",");
    let suffix_text = if suffix_text.is_empty() {
        "-"
    } else {
        &suffix_text
    };
    println!(
        "{id}\t{}\t{depth}\t{budget}\t{:?}\t{}\t{}\t{}\t{settled}\t{}\t{}\t{}",
        hex(code),
        raw.result,
        interpreter.bytecode.pc(),
        raw.gas.remaining(),
        raw.gas.total_gas_spent(),
        budget - settled,
        stack.len(),
        suffix_text
    );
}

pub fn run() {
    use Outcome::{Normal, Oog, Overflow};
    println!(
        "id\tcode_hex\tseed_depth\tlimit\traw_result\traw_pc\traw_remaining\traw_spent\tsettled_remaining\tsettled_used\tobserved_depth\tobserved_suffix_after_seed"
    );
    let full = [&[0x7f], IMMEDIATE.as_slice()].concat();
    let word = U256::from_be_bytes(IMMEDIATE);
    for supplied in 0..32 {
        let mut expected = IMMEDIATE;
        expected[supplied..].fill(0);
        check(
            &format!("trunc-{supplied:02}"),
            &full[..1 + supplied],
            0,
            3,
            Normal(3),
            &[U256::from_be_bytes(expected)],
        );
    }
    check(
        "full-stop-dead",
        &[full.as_slice(), &[0x00, 0x7f, 0xab]].concat(),
        0,
        4,
        Normal(3),
        &[word],
    );
    check(
        "stop-dead",
        &[&[0x00], full.as_slice()].concat(),
        0,
        0,
        Normal(0),
        &[],
    );
    let zero = [&[0x7f], &[0; 32][..]].concat();
    let ones = [&[0x7f], &[0xff; 32][..]].concat();
    check("full-zero", &zero, 0, 3, Normal(3), &[U256::ZERO]);
    check("full-ones", &ones, 0, 3, Normal(3), &[U256::MAX]);
    for depth in [0, 1023, 1024] {
        for gas in [0, 1, 2, 3, 4, 1 << 63, u64::MAX] {
            let (outcome, suffix) = if gas < 3 {
                (Oog, &[][..])
            } else if depth == 1024 {
                (Overflow, &[][..])
            } else {
                (Normal(3), std::slice::from_ref(&word))
            };
            check(
                &format!("depth-{depth}-gas-{gas}"),
                &full,
                depth,
                gas,
                outcome,
                suffix,
            );
        }
    }
    let twice = [full.as_slice(), ones.as_slice()].concat();
    check("prefix-oog", &twice, 1023, 5, Oog, &[word]);
    check("prefix-overflow", &twice, 1023, 6, Overflow, &[word]);
    check("overflow-residual", &full, 1024, 7, Overflow, &[]);
    let mixed = [
        full.as_slice(),
        &[0x80, 0x60, 1, 0x01, 0x03, 0x5a, 0x50, 0x50],
    ]
    .concat();
    for (tag, code, pc_cost) in [
        ("mixed-eof", mixed.clone(), 21),
        ("mixed-stop", [mixed.as_slice(), &[0x00, 0xfe]].concat(), 21),
    ] {
        check(tag, &code, 0, 30, Normal(pc_cost), &[]);
    }
    check(
        "mixed-live",
        &mixed[..mixed.len() - 1],
        0,
        30,
        Normal(19),
        &[U256::from(1)],
    );
    check(
        "mixed-gas-visible",
        &mixed[..mixed.len() - 2],
        0,
        30,
        Normal(17),
        &[U256::from(1), U256::from(13)],
    );
    check("mixed-prefix-oog", &mixed, 0, 16, Oog, &[U256::from(1)]);
}
