//! Literal encodings derived from the historical guest instruction sequences.
//! See the November 27 bitácora for the source revisions and derivation.

use super::*;
use crate::Opcode;

pub(super) fn assert_words(bytes: &[u8], offset: usize, expected: &[u32]) {
    for (index, &word) in expected.iter().enumerate() {
        let at = offset + index * 4;
        let actual = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        assert_eq!(actual, word, "instruction word at image byte {at:#x}");
    }
}

pub(super) fn assert_push_body(bytes: &[u8], start: usize, immediate: u8) {
    assert_words(bytes, start, &[0x0000_82b7, 0x0054_02b3]); // Capacity address.
    assert_words(
        bytes,
        start + 12,
        &[
            0x0000_0293 | (u32::from(immediate) << 20),
            0x0054_b023, // sd t0, 0(s1)
            0x0004_b423, // sd zero, 8(s1)
            0x0004_b823, // sd zero, 16(s1)
            0x0004_bc23, // sd zero, 24(s1)
            0x0204_8493, // addi s1, s1, 32
        ],
    );
}

pub(super) fn assert_pop_body(bytes: &[u8], start: usize) {
    assert_words(bytes, start + 4, &[0xfe04_8493]); // addi s1, s1, -32
}

pub(super) fn assert_dup_body(bytes: &[u8], start: usize) {
    assert_words(bytes, start + 4, &[0x0000_82b7, 0x0054_02b3]);
    assert_words(
        bytes,
        start + 16,
        &[
            0xfe04_b303, // ld t1, -32(s1)
            0xfe84_b383, // ld t2, -24(s1)
            0xff04_be03, // ld t3, -16(s1)
            0xff84_be83, // ld t4, -8(s1)
            0x0064_b023, // sd t1, 0(s1)
            0x0074_b423, // sd t2, 8(s1)
            0x01c4_b823, // sd t3, 16(s1)
            0x01d4_bc23, // sd t4, 24(s1)
            0x0204_8493, // addi s1, s1, 32
        ],
    );
}

pub(super) fn assert_arithmetic_body(bytes: &[u8], start: usize, opcode: Opcode) {
    assert_words(bytes, start, &[0x0404_0293]); // addi t0, s0, 64
    assert_words(
        bytes,
        start + 8,
        &[0xfe04_8513, 0xfc04_8593, 0xfc04_8613], // a0/a1/a2 setup.
    );
    assert_words(bytes, start + 24, &[0xfe04_8493]); // Retire the top slot.
    assert_leaf(bytes, start + 36, opcode);
}

pub(super) fn assert_leaf(bytes: &[u8], start: usize, opcode: Opcode) {
    // One limb at offset zero. Only the two load and single store
    // immediates vary when the same operations process higher limbs.
    let limb = match opcode {
        Opcode::Add => [
            0x0005_3283,
            0x0005_b303,
            0x0062_83b3,
            0x0053_beb3,
            0x01c3_83b3,
            0x01c3_bf33,
            0x01ee_ee33,
            0x0076_3023,
        ],
        Opcode::Sub => [
            0x0005_3283,
            0x0005_b303,
            0x4062_83b3,
            0x0062_beb3,
            0x41c3_82b3,
            0x0053_bf33,
            0x01ee_ee33,
            0x0056_3023,
        ],
    };
    assert_words(bytes, start, &[0x0000_0e13]); // li t3, 0
    for (index, offset) in [0, 8, 16, 24].into_iter().enumerate() {
        let mut expected = limb;
        expected[0] |= offset << 20;
        expected[1] |= offset << 20;
        // All four offsets fit in the low five bits of the S immediate.
        expected[7] |= offset << 7;
        assert_words(bytes, start + 4 + index * 32, &expected);
    }
    assert_words(bytes, start + 132, &[0x0000_8067]); // ret
}

#[test]
#[should_panic(expected = "instruction word at image byte 0x30")]
fn pinned_push_body_rejects_wrong_stack_store() {
    let program = compile(&[0x60, 7]).unwrap();
    let mut bytes = program.machine_code().to_vec();
    // Store t1 instead of the materialized immediate in the low limb.
    bytes[48..52].copy_from_slice(&0x0064_b023_u32.to_le_bytes());
    assert_push_body(&bytes, 32, 7);
}
