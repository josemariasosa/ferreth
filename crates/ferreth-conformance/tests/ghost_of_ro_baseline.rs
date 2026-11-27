use std::{
    env,
    fmt::Write as _,
    fs::File,
    io::Write as _,
    process::{Command, Stdio},
};

use ferreth_compiler::{
    compiler::compile_evm_bytecode, execution::random_u256,
    orchestrator::execute_guest_evm_bytecode_with_initial_stack, rv64::memory::EVM_STACK_CAPACITY,
};
use revm::primitives::U256;

const FIELDS: &str = "specimen\tbytecode\tinitial_stack\tinitial_gas\tassembly_sha256\timage_sha256\timage_bytes\tpublishers\tstatus\texception_code\tfinal_stack\tremaining_gas\tgross_used_gas\tbody_instructions\ttermination_instructions\ttotal_instructions";

fn sha256(bytes: &[u8]) -> String {
    let mut child = Command::new("shasum")
        .args(["-a", "256"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start shasum");
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "shasum failed: {output:?}");
    let hash = std::str::from_utf8(&output.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap();
    assert_eq!(hash.len(), 64);
    assert!(hash.bytes().all(|byte| byte.is_ascii_hexdigit()));
    hash.to_owned()
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut output = String::new();
    for byte in bytes {
        write!(output, "{byte:02x}").unwrap();
    }
    output
}

fn stack_words(mut stack: &[U256]) -> String {
    let mut runs = Vec::new();
    while let Some(word) = stack.first() {
        let count = stack.iter().take_while(|value| *value == word).count();
        let mut run = format!("0x{word:x}");
        if count > 1 {
            write!(run, "*{count}").unwrap();
        }
        runs.push(run);
        stack = &stack[count..];
    }
    format!("[{}]", runs.join(","))
}

fn record(
    output: &mut File,
    id: &str,
    code: &[u8],
    code_input: &str,
    initial_stack: &[U256],
    stack_input: &str,
    gas: u64,
) {
    let program = compile_evm_bytecode(code).unwrap_or_else(|error| panic!("{id}: {error}"));
    let execution = execute_guest_evm_bytecode_with_initial_stack(code, initial_stack, gas)
        .unwrap_or_else(|error| panic!("{id}: {error}"));
    assert_eq!(program.assembly(), execution.assembly(), "{id} assembly");
    assert!(
        program.machine_code() == execution.machine_code(),
        "{id} machine image"
    );

    // Publisher labels appear in image order. The absolute PCs are from the
    // compiled artifact, whose assembler and final-image checks resolve them.
    let roles: Vec<_> = program
        .assembly()
        .lines()
        .filter_map(|line| match line {
            "normal_exit:" => Some("Normal"),
            "push1_stack_overflow_exit:" => Some("Overflow"),
            "binary_stack_underflow_exit:" => Some("Underflow"),
            "out_of_gas_exit:" => Some("OutOfGas"),
            _ => None,
        })
        .collect();
    assert_eq!(roles.len(), program.termination_entry_pcs().len(), "{id}");
    let publishers = roles
        .iter()
        .zip(program.termination_entry_pcs())
        .map(|(role, pc)| format!("{role}@0x{pc:08x}"))
        .collect::<Vec<_>>()
        .join(",");
    let guest = execution.guest_result();
    let metrics = execution.instruction_metrics();
    assert_eq!(guest.gas_limit(), gas, "{id} gas limit");
    let final_stack = if guest.stack() == initial_stack {
        "=initial_stack".to_owned()
    } else {
        stack_words(guest.stack())
    };
    writeln!(
        output,
        "{id}\t{code_input}\t{stack_input}\t{}\t{}\t{}\t{}\t{publishers}\t{:?}\t{}\t{final_stack}\t{}\t{}\t{}\t{}\t{}",
        guest.gas_limit(),
        sha256(program.assembly().as_bytes()),
        sha256(program.machine_code()),
        program.machine_code().len(),
        guest.status(),
        guest.exception_code(),
        guest.remaining_gas(),
        guest.gas_used(),
        metrics.opcode_body(),
        metrics.guest_termination(),
        metrics.total(),
    )
    .unwrap();
}

macro_rules! vectors {
    ($( $test:ident, $id:literal, $code:expr, $limit:literal;
     $raw_result:ident, $raw_remaining:literal, $raw_stack:expr;
     $outcome:expr, $settled:literal, $gross:literal; )+) => {
        fn portable(output: &mut File) {
            $(
                let code: &[u8] = $code;
                record(output, $id, code, &hex_bytes(code), &[], "[]", $limit);
            )+
        }
    };
}

include!("support/adr002_vectors.rs");

#[test]
#[ignore = "explicit identity capture; run research/ghost-of-ro/compare.py"]
fn capture_canonical_observations() {
    let path = env::var_os("FERRETH_GHOST_ACTUAL").expect("output path is required");
    let mut output = File::create_new(path).expect("output path must be new");
    writeln!(output, "{FIELDS}").unwrap();
    portable(&mut output);

    for (id, code, stack, gas) in [
        (
            "original-sample",
            &[0x60, 3, 0x60, 7, 1, 0x60, 20, 0x60, 5, 3, 1][..],
            vec![],
            30,
        ),
        (
            "seeded-add-sub",
            &[1, 3][..],
            vec![U256::from(999), U256::from(1), U256::MAX, U256::from(1)],
            6,
        ),
        (
            "seeded-sub-add-stop",
            &[3, 1, 0][..],
            vec![
                U256::from_limbs([17, 0, 11, 0]),
                U256::from_limbs([0, 0, 0, 7]),
                U256::from_limbs([1, 1, 1, 1]),
                U256::ZERO,
            ],
            9,
        ),
        ("gas-prefix-before-oog", &[0x5a, 0x5a, 0][..], vec![], 3),
    ] {
        record(
            &mut output,
            id,
            code,
            &hex_bytes(code),
            &stack,
            &stack_words(&stack),
            gas,
        );
    }

    let mut seed = 42;
    let full_stack: Vec<_> = (0..EVM_STACK_CAPACITY)
        .map(|_| random_u256(&mut seed))
        .collect();
    let seeded_stack_input = format!(
        "random_u256(seed=42,count=1024,stack_sha256={})",
        sha256(stack_words(&full_stack).as_bytes()),
    );
    for (opcode, count, name) in [
        (&[0x60, 2][..], 46, "push1-46"),
        (&[0x60, 2][..], 47, "push1-47"),
        (&[0x60, 2][..], 55, "push1-55"),
        (&[0x5a][..], 55, "gas-55"),
        (&[0x60, 2][..], 13_795, "capacity-push1"),
        (&[0x5a][..], 13_795, "capacity-gas"),
        (&[0x50][..], 21_842, "capacity-pop"),
        (&[0x80][..], 10_921, "capacity-dup1"),
        (&[1][..], 5_139, "capacity-add"),
        (&[3][..], 5_139, "capacity-sub"),
    ] {
        for stop in [false, true] {
            let name = format!("{name}-{}", if stop { "stop" } else { "eof" });
            let count = if name == "capacity-dup1-stop" {
                count - 1
            } else {
                count
            };
            let mut code = opcode.repeat(count);
            let mut input = format!("{}*{count}", hex_bytes(opcode));
            if stop {
                code.push(0);
                input.push_str("+00");
            }
            let gas = if count <= 47 { u64::MAX } else { 0 };
            record(&mut output, &name, &code, &input, &[], "[]", gas);
            if count == 47 {
                record(
                    &mut output,
                    &format!("{name}-overflow"),
                    &code,
                    &input,
                    &full_stack,
                    &seeded_stack_input,
                    gas,
                );
            }
        }
    }
}
