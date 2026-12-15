use super::parse_hex;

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
