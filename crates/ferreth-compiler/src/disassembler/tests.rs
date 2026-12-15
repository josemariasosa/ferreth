use super::*;

fn texts(bytecode: &[u8]) -> Vec<(usize, String)> {
    disassemble(bytecode)
        .iter()
        .map(|i| (i.pc, i.text()))
        .collect()
}

fn assert_exact_cover(bytecode: &[u8]) {
    let rebuilt: Vec<u8> = disassemble(bytecode)
        .iter()
        .flat_map(|i| i.bytes.clone())
        .collect();
    assert_eq!(rebuilt, bytecode);
    let mut next = 0;
    for instruction in disassemble(bytecode) {
        assert_eq!(instruction.pc, next);
        next += instruction.bytes.len();
    }
    assert_eq!(next, bytecode.len());
}

#[test]
fn empty_bytecode_has_header_only() {
    assert!(disassemble(&[]).is_empty());
    assert_eq!(format_disassembly(&[]), "PC      BYTES       OPCODE\n");
}

#[test]
fn simple_opcodes() {
    assert_eq!(
        texts(&[0x00, 0x01, 0x03, 0x50, 0x80]),
        vec![
            (0, "STOP".into()),
            (1, "ADD".into()),
            (2, "SUB".into()),
            (3, "POP".into()),
            (4, "DUP1".into())
        ]
    );
}

#[test]
fn formats_multiple_instructions_with_byte_offsets() {
    let bytecode = [0x60, 0x05, 0x60, 0x03, 0x50];
    assert_eq!(
        format_disassembly(&disassemble(&bytecode)),
        "PC      BYTES       OPCODE\n\
         0x0000  6005        PUSH1 0x05\n\
         0x0002  6003        PUSH1 0x03\n\
         0x0004  50          POP\n"
    );
    assert_exact_cover(&bytecode);
}

#[test]
fn shows_instructions_after_stop() {
    let bytecode = [0x60, 0x05, 0x00, 0x60, 0x09];
    assert_eq!(
        texts(&bytecode),
        vec![
            (0, "PUSH1 0x05".into()),
            (2, "STOP".into()),
            (3, "PUSH1 0x09".into())
        ]
    );
    assert_exact_cover(&bytecode);
}

#[test]
fn push2_and_push32_consume_their_immediates() {
    assert_eq!(
        texts(&[0x61, 0x01, 0x02, 0x01]),
        vec![(0, "PUSH2 0x0102".into()), (3, "ADD".into())]
    );
    let mut bytecode = vec![0x7f];
    bytecode.extend(1..=32u8);
    bytecode.push(0x50);
    let listing = disassemble(&bytecode);
    assert_eq!(listing.len(), 2);
    assert_eq!(listing[0].bytes.len(), 33);
    assert_eq!(listing[1].pc, 33);
    assert_exact_cover(&bytecode);
}

#[test]
fn opcode_like_immediates_are_not_instructions() {
    let bytecode = [0x62, 0x00, 0x50, 0x60, 0x00];
    assert_eq!(
        texts(&bytecode),
        vec![(0, "PUSH3 0x005060".into()), (4, "STOP".into())]
    );
    assert_exact_cover(&bytecode);
}

#[test]
fn truncated_push_reports_available_and_missing_bytes() {
    let listing = disassemble(&[0x61, 0x01]);
    assert_eq!(listing.len(), 1);
    assert_eq!(listing[0].bytes, vec![0x61, 0x01]);
    assert_eq!(
        listing[0].text(),
        "PUSH2 0x01 (truncated: missing 1 immediate byte)"
    );
    assert_eq!(
        texts(&[0x7f]),
        vec![(
            0,
            "PUSH32 (truncated: missing 32 immediate bytes)".to_string()
        )]
    );
}

#[test]
fn distinguishes_known_uncompiled_invalid_and_undefined() {
    assert_eq!(
        texts(&[0x02, 0xfe, 0x0c, 0x5f]),
        vec![
            (0, "MUL".into()),
            (1, "INVALID".into()),
            (2, "UNKNOWN (0x0c)".into()),
            (3, "PUSH0".into())
        ]
    );
}

#[test]
fn parses_hex_case_insensitively_and_rejects_malformed_input() {
    assert_eq!(parse_hex("6005"), Ok(vec![0x60, 0x05]));
    assert_eq!(parse_hex("7F0aFf"), Ok(vec![0x7f, 0x0a, 0xff]));
    assert_eq!(parse_hex(""), Ok(vec![]));
    assert!(parse_hex("600").unwrap_err().contains("odd length"));
    assert!(parse_hex("60zz").unwrap_err().contains("position 2"));
    assert!(parse_hex("0x60").unwrap_err().contains("'x'"));
    assert!(parse_hex("+560").is_err());
}
