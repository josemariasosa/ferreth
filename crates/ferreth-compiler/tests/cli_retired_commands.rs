use std::process::Command;

#[test]
fn cli_rejects_retired_opcode_commands() {
    let usage = concat!(
        "Usage:\n",
        "  ferreth-compiler execute --bytecode HEX [--gas U64] [--show-rv64]\n",
        "  ferreth-compiler decode --bytecode HEX\n",
    );

    for args in [
        &["translate", "--op", "ADD"][..],
        &["translate", "--op", "SUB"],
        &["translate", "--op", "PUSH1", "--value", "5"],
        &["execute", "--op", "ADD", "--a", "5", "--b", "3"],
        &["execute", "--op", "SUB", "--a", "5", "--b", "3"],
        &["execute", "--op", "POP"],
        &["execute", "--op", "DUP1"],
        &["execute", "--op", "PUSH1", "--value", "5"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_ferreth-compiler"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
        assert_eq!(String::from_utf8(output.stderr).unwrap(), usage, "{args:?}");
    }
}
