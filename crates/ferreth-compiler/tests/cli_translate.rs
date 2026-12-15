use std::process::Command;

use ferreth_compiler::Opcode;

#[test]
fn cli_translate_rejects_push1_and_preserves_standalone_arithmetic() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ferreth-compiler"))
            .args(args)
            .output()
            .unwrap()
    };

    let retired = run(&["translate", "--op", "PUSH1", "--value", "5"]);
    assert_eq!(retired.status.code(), Some(1), "{retired:?}");
    assert!(retired.stdout.is_empty(), "{retired:?}");
    let usage = String::from_utf8(retired.stderr).unwrap();
    assert!(usage.starts_with("Usage:\n"), "{usage}");
    let translations: Vec<_> = usage
        .lines()
        .filter(|line| line.starts_with("  ferreth-compiler translate "))
        .collect();
    assert_eq!(translations, ["  ferreth-compiler translate --op ADD|SUB"]);
    assert!(usage.contains("  ferreth-compiler execute --op PUSH1 --value 0..255\n"));
    assert!(usage.contains("  ferreth-compiler execute --bytecode HEX [--gas U64] [--show-rv64]\n"));

    for (operation, opcode) in [("ADD", Opcode::Add), ("SUB", Opcode::Sub)] {
        let output = run(&["translate", "--op", operation]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        assert_eq!(String::from_utf8(output.stdout).unwrap(), opcode.assembly());
    }
}
