//! Independent word and transfer contract for the post-static-charge MLOAD body.
use super::{
    mstore::{append, constant, cost, i, r, s},
    pc_at_word, Image, Site, BGEU, BLTU, S0, S1, T0, ZERO,
};
use crate::rv64::memory::{EVM_STACK_REGION, MAX_AFFORDABLE_MEMORY_WORDS};

const META: u32 = 6;
const LIMIT: u32 = 7;
const OFFSET: u32 = 10;
const TARGET: u32 = 11;
const ACTIVE: u32 = 12;
const DELTA: u32 = 13;
const BYTE: u32 = 14;
const RESULT: u32 = 15;
const ADDRESS: u32 = 28;

pub(super) fn verify_body(
    image: &Image<'_>,
    start: u64,
    underflow: u64,
    oog: u64,
    resource: u64,
) -> Result<u64, String> {
    let pc = |word| pc_at_word(start, word);
    let mut sites = Vec::with_capacity(160);
    append(&mut sites, [i(0x13, 0, LIMIT, S0, 32)]);
    sites.push(Site::branch(1, BLTU, S1, LIMIT, pc(157)?));
    append(
        &mut sites,
        [
            i(0x03, 3, BYTE, S1, -24),
            i(0x03, 3, RESULT, S1, -16),
            i(0x03, 3, 16, S1, -8),
            r(0, 6, BYTE, BYTE, RESULT),
            r(0, 6, BYTE, BYTE, 16),
        ],
    );
    sites.push(Site::branch(7, 1, BYTE, ZERO, pc(158)?));
    append(&mut sites, [i(0x03, 3, OFFSET, S1, -32)]);
    constant(&mut sites, (MAX_AFFORDABLE_MEMORY_WORDS - 1) * 32, 33);
    sites.push(Site::branch(16, BLTU, LIMIT, OFFSET, pc(158)?));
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
    append(&mut sites, cost(ACTIVE, BYTE));
    append(&mut sites, [r(0x20, 0, DELTA, DELTA, BYTE)]);
    sites.push(Site::branch(39, BLTU, T0, DELTA, pc(158)?));
    sites.push(Site::jal(40, ZERO, pc(42)?));
    append(
        &mut sites,
        [
            i(0x13, 0, TARGET, ACTIVE, 0),
            i(0x03, 3, LIMIT, META, 168), // ld t2, 0xa8(t1): runtime available_memory_words
        ],
    );
    sites.push(Site::branch(43, BLTU, LIMIT, TARGET, pc(159)?));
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
    for limb in 0..4 {
        let source_offset = (3 - limb) * 8;
        let destination_offset = -32 + limb * 8;
        append(&mut sites, [i(0x13, 0, RESULT, ZERO, 0)]);
        for byte in 0..8 {
            let shift = 56 - 8 * byte;
            append(
                &mut sites,
                [
                    i(0x03, 4, BYTE, ADDRESS, source_offset + byte),
                    i(0x13, 1, BYTE, BYTE, shift),
                    r(0, 6, RESULT, RESULT, BYTE),
                ],
            );
        }
        append(&mut sites, [s(3, S1, RESULT, destination_offset)]);
    }
    sites.extend([
        Site::branch(154, 0, TARGET, ACTIVE, pc(156)?),
        Site::fixed(155, s(3, META, TARGET, 56)),
        Site::jal(156, ZERO, pc(160)?),
        Site::jal(157, ZERO, underflow),
        Site::jal(158, ZERO, oog),
        Site::jal(159, ZERO, resource),
    ]);
    if sites.len() != 160 {
        return Err("incomplete MLOAD word specification".to_owned());
    }
    image.verify_block(start, 160, &sites)?;
    pc(160)
}
