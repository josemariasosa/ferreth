use super::{add_u256, sub_u256, Opcode};

#[test]
fn identifies_add_opcode() {
    assert_eq!(Opcode::from_byte(0x01), Some(Opcode::Add));
    assert_eq!(Opcode::from_byte(0x03), Some(Opcode::Sub));
    assert_eq!(Opcode::from_byte(0x00), None);
}

#[test]
fn zero_operands() {
    assert_eq!(add_u256([0; 4], [0; 4]), [0; 4]);
}

#[test]
fn simple_addition() {
    assert_eq!(add_u256([5, 0, 0, 0], [7, 0, 0, 0]), [12, 0, 0, 0]);
}

#[test]
fn carry_across_limb_boundary() {
    assert_eq!(add_u256([u64::MAX, 0, 0, 0], [1, 0, 0, 0]), [0, 1, 0, 0]);
}

#[test]
fn carry_propagates_through_all_limbs() {
    assert_eq!(
        add_u256([u64::MAX, u64::MAX, u64::MAX, 0], [1, 0, 0, 0]),
        [0, 0, 0, 1]
    );
}

#[test]
fn overflow_wraps_to_zero() {
    assert_eq!(add_u256([u64::MAX; 4], [1, 0, 0, 0]), [0; 4]);
}

#[test]
fn randomized_against_u128_limb_arithmetic() {
    let mut state = 0x1234_5678_9abc_def0_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..10_000 {
        let a = std::array::from_fn(|_| next());
        let b = std::array::from_fn(|_| next());
        let mut expected = [0; 4];
        let mut carry = 0_u128;
        for i in 0..4 {
            let sum = u128::from(a[i]) + u128::from(b[i]) + carry;
            expected[i] = sum as u64;
            carry = sum >> 64;
        }
        assert_eq!(add_u256(a, b), expected, "a={a:?}, b={b:?}");
    }
}

#[test]
fn subtraction_borrows_across_limb_boundary() {
    assert_eq!(sub_u256([0, 1, 0, 0], [1, 0, 0, 0]), [u64::MAX, 0, 0, 0]);
}

#[test]
fn subtraction_borrows_through_all_limbs() {
    assert_eq!(
        sub_u256([0, 0, 0, 1], [1, 0, 0, 0]),
        [u64::MAX, u64::MAX, u64::MAX, 0]
    );
}

#[test]
fn subtraction_wraps_modulo_u256() {
    assert_eq!(sub_u256([0; 4], [1, 0, 0, 0]), [u64::MAX; 4]);
}

#[test]
fn randomized_subtraction_against_u128_limb_arithmetic() {
    let mut state = 0x0fed_cba9_8765_4321_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..10_000 {
        let a = std::array::from_fn(|_| next());
        let b = std::array::from_fn(|_| next());
        let mut expected = [0; 4];
        let mut borrow = 0_u128;
        for i in 0..4 {
            let minuend = u128::from(a[i]);
            let subtrahend = u128::from(b[i]) + borrow;
            expected[i] = minuend.wrapping_sub(subtrahend) as u64;
            borrow = u128::from(minuend < subtrahend);
        }
        assert_eq!(sub_u256(a, b), expected, "a={a:?}, b={b:?}");
    }
}
