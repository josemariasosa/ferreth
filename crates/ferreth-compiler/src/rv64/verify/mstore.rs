//! Independent word and transfer contract for the post-static-charge MSTORE body.
use super::{pc_at_word, Image, Site, BGEU, BLTU, S0, S1, T0, ZERO};
use crate::rv64::memory::{EVM_STACK_REGION, MAX_AFFORDABLE_MEMORY_WORDS};

const META: u32 = 6;
const LIMIT: u32 = 7;
const OFFSET: u32 = 10;
const TARGET: u32 = 11;
const ACTIVE: u32 = 12;
const DELTA: u32 = 13;
const LOW: u32 = 14;
const HIGH: u32 = 15;
const LINEAR: u32 = 16;
const ADDRESS: u32 = 28;

pub(super) fn verify_body(
    image: &Image<'_>,
    start: u64,
    underflow: u64,
    oog: u64,
    resource: u64,
) -> Result<u64, String> {
    let pc = |word| pc_at_word(start, word);
    let next = pc(125)?;
    let mut sites = Vec::with_capacity(125);
    append(&mut sites, [i(0x13, 0, LIMIT, S0, 64)]);
    sites.push(Site::branch(1, BLTU, S1, LIMIT, pc(122)?));
    append(
        &mut sites,
        [
            i(0x03, 3, LOW, S1, -24),
            i(0x03, 3, HIGH, S1, -16),
            i(0x03, 3, LINEAR, S1, -8),
            r(0, 6, LOW, LOW, HIGH),
            r(0, 6, LOW, LOW, LINEAR),
        ],
    );
    sites.push(Site::branch(7, 1, LOW, ZERO, pc(123)?));
    append(&mut sites, [i(0x03, 3, OFFSET, S1, -32)]);
    constant(&mut sites, (MAX_AFFORDABLE_MEMORY_WORDS - 1) * 32, 33);
    sites.push(Site::branch(16, BLTU, LIMIT, OFFSET, pc(123)?));
    // The range guard implies offset + 63 fits. The low five bits
    // implement the ceiling of the exclusive end (offset + 32).
    append(
        &mut sites,
        [
            i(0x13, 0, TARGET, OFFSET, 63),
            i(0x13, 5, TARGET, TARGET, 5),
            i(0x03, 3, ACTIVE, META, 56),
            i(0x13, 0, DELTA, ZERO, 0),
        ],
    );
    sites.push(Site::branch(21, BGEU, ACTIVE, TARGET, pc(41)?));
    append(&mut sites, cost(TARGET, DELTA));
    append(&mut sites, cost(ACTIVE, LOW));
    append(&mut sites, [r(0x20, 0, DELTA, DELTA, LOW)]);
    sites.push(Site::branch(39, BLTU, T0, DELTA, pc(123)?));
    sites.push(Site::jal(40, ZERO, pc(42)?));
    append(
        &mut sites,
        [
            i(0x13, 0, TARGET, ACTIVE, 0),
            i(0x03, 3, LIMIT, META, 168), // ld t2, 0xa8(t1): runtime available_memory_words
        ],
    );
    sites.push(Site::branch(43, BLTU, LIMIT, TARGET, pc(124)?));
    sites.push(Site::branch(44, 0, DELTA, ZERO, pc(47)?));
    append(
        &mut sites,
        [
            r(0x20, 0, T0, T0, DELTA),
            s(3, META, T0, 32),
            EVM_STACK_REGION.size() as u32 | (LIMIT << 7) | 0x37, // lui; memory starts at stack end.
            r(0, 0, ADDRESS, S0, LIMIT),
            r(0, 0, ADDRESS, ADDRESS, OFFSET),
        ],
    );
    for limb in (0..4).rev() {
        append(&mut sites, [i(0x03, 3, LOW, S1, -64 + 8 * limb)]);
        for byte in 0..8 {
            append(
                &mut sites,
                [
                    i(0x13, 5, HIGH, LOW, 8 * (7 - byte)),
                    s(0, ADDRESS, HIGH, (3 - limb) * 8 + byte),
                ],
            );
        }
    }
    sites.push(Site::branch(118, 0, TARGET, ACTIVE, pc(120)?));
    append(
        &mut sites,
        [s(3, META, TARGET, 56), i(0x13, 0, S1, S1, -64)],
    );
    sites.extend([
        Site::jal(121, ZERO, next),
        Site::jal(122, ZERO, underflow),
        Site::jal(123, ZERO, oog),
        Site::jal(124, ZERO, resource),
    ]);
    if sites.len() != 125 {
        return Err("incomplete MSTORE word specification".to_owned());
    }
    image.verify_block(start, 125, &sites)?;
    Ok(next)
}

pub(super) fn cost(words: u32, output: u32) -> [u32; 8] {
    [
        r(1, 3, HIGH, words, words), // MULHU
        r(1, 0, LOW, words, words),  // MUL
        i(0x13, 1, HIGH, HIGH, 55),
        i(0x13, 5, LOW, LOW, 9),
        r(0, 6, LOW, LOW, HIGH),
        i(0x13, 1, LINEAR, words, 1),
        r(0, 0, LINEAR, LINEAR, words),
        r(0, 0, output, LOW, LINEAR),
    ]
}

pub(super) fn constant(sites: &mut Vec<Site>, value: u64, high_shift: u32) {
    append(
        sites,
        [i(0x13, 0, LIMIT, ZERO, (value >> high_shift) as i32)],
    );
    for shift in (0..high_shift).step_by(11).rev() {
        append(
            sites,
            [
                i(0x13, 1, LIMIT, LIMIT, 11),
                i(0x13, 0, LIMIT, LIMIT, ((value >> shift) & 0x7ff) as i32),
            ],
        );
    }
}

pub(super) fn append(sites: &mut Vec<Site>, words: impl IntoIterator<Item = u32>) {
    for word in words {
        sites.push(Site::fixed(sites.len() as u64, word));
    }
}

pub(super) fn i(op: u32, funct: u32, rd: u32, rs: u32, imm: i32) -> u32 {
    ((imm as u32 & 0xfff) << 20) | (rs << 15) | (funct << 12) | (rd << 7) | op
}

pub(super) fn r(funct7: u32, funct3: u32, rd: u32, rs1: u32, rs2: u32) -> u32 {
    (funct7 << 25) | (rs2 << 20) | (rs1 << 15) | (funct3 << 12) | (rd << 7) | 0x33
}

pub(super) fn s(funct: u32, address: u32, value: u32, imm: i32) -> u32 {
    let imm = imm as u32 & 0xfff;
    ((imm >> 5) << 25) | (value << 20) | (address << 15) | (funct << 12) | ((imm & 31) << 7) | 0x23
}
