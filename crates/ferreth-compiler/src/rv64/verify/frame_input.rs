//! Independent word and transfer contract for post-static-charge `CALLER` (`0x33`)
//! and `CALLVALUE` (`0x34`) bodies.
//!
//! Derives exact machine words independently of lowering helpers:
//! - verifies the stack-capacity guard dominates every stack write and `s1` advance;
//! - binds `CALLER` strictly to metadata `[+0x58, +0x78)` and `CALLVALUE` strictly
//!   to metadata `[+0x78, +0x98)`;
//! - permits zero writes to `METADATA_REGION` or EVM linear memory.

use super::{
    mstore::{append, i, r, s},
    pc_at_word, Image, Site, BGEU, S0, S1, T0, ZERO,
};
use crate::rv64::memory::{EVM_STACK_REGION, EVM_WORD_SIZE};

const META: u32 = 6; // t1, established as METADATA_REGION.start() by verify_charge.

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
