//! Independent word and transfer contracts for post-static-charge frame-input
//! opcode bodies: `CALLER` (`0x33`), `CALLVALUE` (`0x34`), `CALLDATALOAD`
//! (`0x35`), and `CALLDATASIZE` (`0x36`).
//!
//! Derives exact machine words independently of lowering helpers:
//! - verifies stack-capacity / stack-depth guards dominate all stack accesses;
//! - binds `CALLER` to `[+0x58, +0x78)`, `CALLVALUE` to `[+0x78, +0x98)`,
//!   `CALLDATASIZE` to `+0x98`, and `CALLDATALOAD` strictly to `+0x98`, `+0xa0`,
//!   and per-byte `i < calldata_len - offset` guarded `lbu` loads;
//! - permits zero writes to `METADATA_REGION`, calldata, or EVM linear memory.

use super::{
    mstore::{append, i, r, s},
    pc_at_word, Image, Site, BGEU, BLTU, S0, S1, T0, T2, ZERO,
};
use crate::rv64::memory::{EVM_STACK_REGION, EVM_WORD_SIZE};

const META: u32 = 6; // t1, established as METADATA_REGION.start() by verify_charge.
const BNE: u32 = 1;
const A0: u32 = 10;
const A1: u32 = 11;
const A2: u32 = 12;
const A4: u32 = 14;
const A5: u32 = 15;
const A6: u32 = 16;
const T3: u32 = 28;

pub(super) fn verify_body(
    image: &Image<'_>,
    start: u64,
    field_offset: i32,
    overflow: u64,
) -> Result<u64, String> {
    let pc = |word| pc_at_word(start, word);
    let next = pc(14)?;
    let mut sites = Vec::with_capacity(14);
    append(
        &mut sites,
        [
            EVM_STACK_REGION.size() as u32 | (T0 << 7) | 0x37, // lui t0, stack_pages
            r(0, 0, T0, S0, T0),                               // add t0, s0, t0
        ],
    );
    sites.push(Site::branch(2, BGEU, S1, T0, pc(13)?));
    for limb in 0..4 {
        let src = field_offset + limb * 8;
        let dst = limb * 8;
        append(
            &mut sites,
            [
                i(0x03, 3, T0, META, src), // ld t0, src(t1)
                s(3, S1, T0, dst),         // sd t0, dst(s1)
            ],
        );
    }
    append(&mut sites, [i(0x13, 0, S1, S1, EVM_WORD_SIZE as i32)]); // addi s1, s1, 32
    sites.extend([Site::jal(12, ZERO, next), Site::jal(13, ZERO, overflow)]);
    if sites.len() != 14 {
        return Err("incomplete frame-input word specification".to_owned());
    }
    image.verify_block(start, 14, &sites)?;
    Ok(next)
}

pub(super) fn verify_calldatasize_body(
    image: &Image<'_>,
    start: u64,
    overflow: u64,
) -> Result<u64, String> {
    let pc = |word| pc_at_word(start, word);
    let next = pc(11)?;
    let mut sites = Vec::with_capacity(11);
    append(
        &mut sites,
        [
            EVM_STACK_REGION.size() as u32 | (T0 << 7) | 0x37, // lui t0, stack_pages
            r(0, 0, T0, S0, T0),                               // add t0, s0, t0
        ],
    );
    sites.push(Site::branch(2, BGEU, S1, T0, pc(10)?));
    append(
        &mut sites,
        [
            i(0x03, 3, T0, META, 0x98),               // ld t0, 152(t1)
            s(3, S1, T0, 0),                          // sd t0, 0(s1)
            s(3, S1, ZERO, 8),                        // sd zero, 8(s1)
            s(3, S1, ZERO, 16),                       // sd zero, 16(s1)
            s(3, S1, ZERO, 24),                       // sd zero, 24(s1)
            i(0x13, 0, S1, S1, EVM_WORD_SIZE as i32), // addi s1, s1, 32
        ],
    );
    sites.extend([Site::jal(9, ZERO, next), Site::jal(10, ZERO, overflow)]);
    if sites.len() != 11 {
        return Err("incomplete CALLDATASIZE word specification".to_owned());
    }
    image.verify_block(start, 11, &sites)?;
    Ok(next)
}

pub(super) fn verify_calldataload_body(
    image: &Image<'_>,
    start: u64,
    underflow: u64,
) -> Result<u64, String> {
    let pc = |word| pc_at_word(start, word);
    let next = pc(189)?;
    let zero_word = pc(183)?;
    let underflow_site = pc(188)?;
    let mut sites = Vec::with_capacity(189);
    append(&mut sites, [i(0x13, 0, T2, S0, 32)]); // addi t2, s0, 32
    sites.push(Site::branch(1, BLTU, S1, T2, underflow_site));
    append(
        &mut sites,
        [
            i(0x03, 3, A4, S1, -24), // ld a4, -24(s1)
            i(0x03, 3, A5, S1, -16), // ld a5, -16(s1)
            i(0x03, 3, A6, S1, -8),  // ld a6, -8(s1)
            r(0, 6, A4, A4, A5),     // or a4, a4, a5
            r(0, 6, A4, A4, A6),     // or a4, a4, a6
        ],
    );
    sites.push(Site::branch(7, BNE, A4, ZERO, zero_word));
    append(
        &mut sites,
        [
            i(0x03, 3, A0, S1, -32),    // ld a0, -32(s1)
            i(0x03, 3, A1, META, 0x98), // ld a1, 152(t1): calldata_len
        ],
    );
    sites.push(Site::branch(10, BGEU, A0, A1, zero_word));
    append(
        &mut sites,
        [
            r(0x20, 0, A2, A1, A0),     // sub a2, a1, a0: remaining bytes >= 1
            i(0x03, 3, T3, META, 0xa0), // ld t3, 160(t1): calldata_base
            r(0, 0, T3, T3, A0),        // add t3, t3, a0: bounded source address
        ],
    );
    for limb in 0..4u64 {
        let limb_base = 14 + limb * 42;
        let store_pc = pc(limb_base + 41)?;
        let source_offset = (3 - limb as i32) * 8;
        let destination_offset = -32 + (limb as i32) * 8;
        append(&mut sites, [i(0x13, 0, A5, ZERO, 0)]); // addi a5, zero, 0
        for byte in 0..8u64 {
            let byte_index = source_offset + byte as i32;
            let shift = 56 - 8 * byte as i32;
            let guard_index = limb_base + 1 + byte * 5 + 1;
            append(&mut sites, [i(0x13, 0, T2, ZERO, byte_index)]); // addi t2, zero, byte_index
            sites.push(Site::branch(guard_index, BGEU, T2, A2, store_pc));
            append(
                &mut sites,
                [
                    i(0x03, 4, A4, T3, byte_index), // lbu a4, byte_index(t3)
                    i(0x13, 1, A4, A4, shift),      // slli a4, a4, shift
                    r(0, 6, A5, A5, A4),            // or a5, a5, a4
                ],
            );
        }
        append(&mut sites, [s(3, S1, A5, destination_offset)]); // sd a5, dst(s1)
    }
    sites.push(Site::jal(182, ZERO, next));
    append(
        &mut sites,
        [
            s(3, S1, ZERO, -32), // sd zero, -32(s1)
            s(3, S1, ZERO, -24), // sd zero, -24(s1)
            s(3, S1, ZERO, -16), // sd zero, -16(s1)
            s(3, S1, ZERO, -8),  // sd zero, -8(s1)
        ],
    );
    sites.extend([Site::jal(187, ZERO, next), Site::jal(188, ZERO, underflow)]);
    if sites.len() != 189 {
        return Err("incomplete CALLDATALOAD word specification".to_owned());
    }
    image.verify_block(start, 189, &sites)?;
    Ok(next)
}
