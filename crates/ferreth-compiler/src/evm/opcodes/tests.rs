use super::{mnemonic, push_width};

#[test]
fn matches_cancun_mnemonics_for_every_byte() {
    // Cancun coverage matrix, grouped by high nibble. A dash marks an undefined byte.
    let rows = [
        "STOP ADD MUL SUB DIV SDIV MOD SMOD ADDMOD MULMOD EXP SIGNEXTEND - - - -", // 00–0f
        "LT GT SLT SGT EQ ISZERO AND OR XOR NOT BYTE SHL SHR SAR - -", // 10–1f
        "KECCAK256 - - - - - - - - - - - - - - -", // 20–2f
        "ADDRESS BALANCE ORIGIN CALLER CALLVALUE CALLDATALOAD CALLDATASIZE CALLDATACOPY CODESIZE CODECOPY GASPRICE EXTCODESIZE EXTCODECOPY RETURNDATASIZE RETURNDATACOPY EXTCODEHASH", // 30–3f
        "BLOCKHASH COINBASE TIMESTAMP NUMBER PREVRANDAO GASLIMIT CHAINID SELFBALANCE BASEFEE BLOBHASH BLOBBASEFEE - - - - -", // 40–4f
        "POP MLOAD MSTORE MSTORE8 SLOAD SSTORE JUMP JUMPI PC MSIZE GAS JUMPDEST TLOAD TSTORE MCOPY PUSH0", // 50–5f
        "PUSH1 PUSH2 PUSH3 PUSH4 PUSH5 PUSH6 PUSH7 PUSH8 PUSH9 PUSH10 PUSH11 PUSH12 PUSH13 PUSH14 PUSH15 PUSH16", // 60–6f
        "PUSH17 PUSH18 PUSH19 PUSH20 PUSH21 PUSH22 PUSH23 PUSH24 PUSH25 PUSH26 PUSH27 PUSH28 PUSH29 PUSH30 PUSH31 PUSH32", // 70–7f
        "DUP1 DUP2 DUP3 DUP4 DUP5 DUP6 DUP7 DUP8 DUP9 DUP10 DUP11 DUP12 DUP13 DUP14 DUP15 DUP16", // 80–8f
        "SWAP1 SWAP2 SWAP3 SWAP4 SWAP5 SWAP6 SWAP7 SWAP8 SWAP9 SWAP10 SWAP11 SWAP12 SWAP13 SWAP14 SWAP15 SWAP16", // 90–9f
        "LOG0 LOG1 LOG2 LOG3 LOG4 - - - - - - - - - - -", // a0–af
        "- - - - - - - - - - - - - - - -", // b0–bf
        "- - - - - - - - - - - - - - - -", // c0–cf
        "- - - - - - - - - - - - - - - -", // d0–df
        "- - - - - - - - - - - - - - - -", // e0–ef
        "CREATE CALL CALLCODE RETURN DELEGATECALL CREATE2 - - - - STATICCALL - - REVERT INVALID SELFDESTRUCT", // f0–ff
    ];
    let mut names = rows.into_iter().flat_map(str::split_ascii_whitespace);
    let mut defined = 0;
    for opcode in u8::MIN..=u8::MAX {
        let name = names.next().expect("one entry for every opcode byte");
        let expected = (name != "-").then_some(name);
        let actual = mnemonic(opcode);
        assert_eq!(actual.as_deref(), expected, "opcode 0x{opcode:02x}");
        defined += usize::from(actual.is_some());
    }
    assert!(names.next().is_none());
    assert_eq!(defined, 149);
}

#[test]
fn matches_push_widths_for_every_byte() {
    let mut widths = [None; 256];
    for (width, expected) in widths[0x5f..=0x7f].iter_mut().enumerate() {
        *expected = Some(width);
    }

    for (opcode, expected) in (u8::MIN..=u8::MAX).zip(widths) {
        assert_eq!(push_width(opcode), expected, "opcode 0x{opcode:02x}");
    }
}
