use super::Opcode;

#[test]
fn identifies_add_opcode() {
    assert_eq!(Opcode::from_byte(0x01), Some(Opcode::Add));
    assert_eq!(Opcode::from_byte(0x03), Some(Opcode::Sub));
    assert_eq!(Opcode::from_byte(0x00), None);
}
