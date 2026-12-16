//! Command-line entry point for Ferreth's compiler and guest diagnostics.
//!
//! Parses inputs, selects library operations, and formats diagnostics and exit
//! codes. The library owns EVM disassembly, bytecode compilation and
//! verification, and RV64 guest execution and result validation. The CLI
//! exposes bytecode disassembly and execution with optional linked RV64 diagnostics.

use std::process::ExitCode;

use ferreth_compiler::{
    compiler::{
        OUT_OF_GAS_EXCEPTION_CODE, PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE,
        PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE,
    },
    decode,
    disassembler::{disassemble, format_disassembly, parse_hex},
    orchestrator::execute_guest_evm_bytecode,
    rv64::guest::GuestExecutionStatus,
};

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("execute") => execute(&args[1..]),
        Some("decode") => decode_command(&args[1..]),
        _ => usage_failure(),
    }
}

/// Runs a bytecode frame via the orchestrator.
///
/// The frame starts with an empty stack and defaults to `u64::MAX` frame gas.
/// A validated guest exception is a reported result with a successful exit code.
fn execute(args: &[String]) -> ExitCode {
    let [option, bytecode, options @ ..] = args else {
        return usage_failure();
    };
    if option != "--bytecode" {
        return usage_failure();
    }
    let (budget, show_rv64) = match options {
        [flag, rest @ ..] | [rest @ .., flag] if flag == "--show-rv64" => (rest, true),
        _ => (options, false),
    };
    let gas_limit = match budget {
        [] => u64::MAX,
        [flag, value] if flag == "--gas" => {
            let Some(gas_limit) = parse_u64(value) else {
                return usage_failure();
            };
            gas_limit
        }
        _ => return usage_failure(),
    };
    let bytecode = match parse_hex(bytecode) {
        Ok(bytecode) => bytecode,
        Err(error) => {
            eprintln!("invalid bytecode hex: {error}");
            return usage_failure();
        }
    };
    match (
        decode(&bytecode),
        execute_guest_evm_bytecode(&bytecode, gas_limit),
    ) {
        (Ok(instructions), Ok(result)) => {
            let guest = result.guest_result();
            println!("Decoded instructions: {instructions:?}");
            println!("Final status: {:?}", guest.status());
            if let Some(reason) = guest.success_reason() {
                println!("Success reason: {reason:?}");
                if reason == ferreth_compiler::rv64::guest::GuestSuccessReason::Return {
                    if let Err(error) = print_return_data(guest.return_data()) {
                        eprintln!("could not write return data: {error}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            if guest.status() == GuestExecutionStatus::GuestException {
                let code = guest.exception_code();
                let name = match code {
                    PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE => "StackOverflow",
                    PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE => "StackUnderflow",
                    OUT_OF_GAS_EXCEPTION_CODE => "OutOfGas",
                    _ => unreachable!("GuestResult validates exception codes"),
                };
                println!("Guest exception: {name} ({code})");
            }
            println!("Initial frame gas: {}", guest.gas_limit());
            println!("Remaining frame gas: {}", guest.remaining_gas());
            println!("Gross gas used: {}", guest.gas_used());
            println!("Final stack: {:?}", guest.stack());
            let metrics = result.instruction_metrics();
            println!("Dynamic RV64 instruction count: {}", metrics.total());
            if show_rv64 {
                println!("Linked RV64 assembly:");
                print!("{}", result.assembly());
                println!("Machine-code words:");
                for word in result.machine_code().as_chunks::<4>().0 {
                    println!("  0x{:08x}", u32::from_le_bytes(*word));
                }
                println!(
                    "Dynamic RV64 instruction breakdown: opcode body {}, termination {}",
                    metrics.opcode_body(),
                    metrics.guest_termination(),
                );
            }
            ExitCode::SUCCESS
        }
        (Err(error), _) => {
            eprintln!("bytecode decoding failed: {error}");
            ExitCode::FAILURE
        }
        (_, Err(error)) => {
            eprintln!("bytecode execution failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print_return_data(bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut stdout = std::io::stdout().lock();
    write!(stdout, "Return data: 0x")?;
    for &byte in bytes {
        write!(stdout, "{byte:02x}")?;
    }
    writeln!(stdout)
}

/// Prints static Cancun disassembly, including instructions beyond `STOP`.
fn decode_command(args: &[String]) -> ExitCode {
    let [option, hex] = args else {
        return usage_failure();
    };
    if option != "--bytecode" {
        return usage_failure();
    }
    match parse_hex(hex) {
        Ok(bytecode) => {
            print!("{}", format_disassembly(&disassemble(&bytecode)));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("invalid bytecode hex: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Parses a decimal or lowercase `0x`-prefixed hexadecimal CLI value.
fn parse_u64(value: &str) -> Option<u64> {
    value.strip_prefix("0x").map_or_else(
        || value.parse().ok(),
        |hex| u64::from_str_radix(hex, 16).ok(),
    )
}

fn usage_failure() -> ExitCode {
    eprintln!("Usage:\n  ferreth-compiler execute --bytecode HEX [--gas U64] [--show-rv64]\n  ferreth-compiler decode --bytecode HEX");
    ExitCode::FAILURE
}
