//! Independent post-charge templates for U256 word operations.

use super::{
    mstore::{append, i, r, s},
    pc_at_word, Image, Site, BGEU, BLTU, S0, S1, T0, T2, ZERO,
};
use crate::WordOp;

const T1: u32 = 6;

pub(super) fn verify_body(
    image: &Image<'_>,
    start: u64,
    op: WordOp,
    underflow: u64,
) -> Result<u64, String> {
    // Count every post-charge word, including the two outgoing transfers.
    let words = match op {
        WordOp::Lt | WordOp::Gt | WordOp::Slt => 24,
        WordOp::Eq => 27,
        WordOp::Iszero => 17,
        WordOp::And | WordOp::Or => 21,
        WordOp::Not => 15,
    };
    let next = pc_at_word(start, words)?;
    let fault = pc_at_word(start, words - 1)?;
    let mut sites = Vec::with_capacity(words as usize);
    let destination = match op {
        WordOp::Iszero | WordOp::Not => {
            sites.push(Site::branch(0, BGEU, S0, S1, fault));
            -32
        }
        _ => {
            append(&mut sites, [i(0x13, 0, T0, S0, 64)]);
            sites.push(Site::branch(1, BLTU, S1, T0, fault));
            -64
        }
    };
    match op {
        WordOp::Lt | WordOp::Gt | WordOp::Slt => {
            // The first unequal limb from most to least significant decides.
            // Only SLT's highest limb uses signed comparison.
            let write = pc_at_word(start, 17)?;
            for limb in (0..4).rev() {
                let funct3 = if op == WordOp::Slt && limb == 3 { 2 } else { 3 };
                let (lhs, rhs) = if op == WordOp::Gt { (T1, T0) } else { (T0, T1) };
                append(
                    &mut sites,
                    [
                        i(0x03, 3, T0, S1, -32 + 8 * limb),
                        i(0x03, 3, T1, S1, -64 + 8 * limb),
                        r(0, funct3, T2, lhs, rhs),
                    ],
                );
                if limb != 0 {
                    sites.push(Site::branch(sites.len() as u64, 1, T0, T1, write));
                }
            }
        }
        WordOp::Eq | WordOp::Iszero => {
            append(&mut sites, [i(0x13, 0, T2, ZERO, 0)]);
            for limb in 0..4 {
                append(&mut sites, [i(0x03, 3, T0, S1, -32 + 8 * limb)]);
                if op == WordOp::Eq {
                    append(
                        &mut sites,
                        [i(0x03, 3, T1, S1, -64 + 8 * limb), r(0, 4, T0, T0, T1)],
                    );
                }
                append(&mut sites, [r(0, 6, T2, T2, T0)]);
            }
            append(&mut sites, [i(0x13, 3, T2, T2, 1)]);
        }
        WordOp::And | WordOp::Or | WordOp::Not => {
            for limb in 0..4 {
                append(&mut sites, [i(0x03, 3, T0, S1, -32 + 8 * limb)]);
                match op {
                    WordOp::And | WordOp::Or => {
                        let funct3 = if op == WordOp::And { 7 } else { 6 };
                        append(
                            &mut sites,
                            [i(0x03, 3, T1, S1, -64 + 8 * limb), r(0, funct3, T0, T0, T1)],
                        );
                    }
                    WordOp::Not => append(&mut sites, [i(0x13, 4, T0, T0, -1)]),
                    _ => unreachable!(),
                }
                append(&mut sites, [s(3, S1, T0, destination + 8 * limb)]);
            }
        }
    }
    if matches!(
        op,
        WordOp::Lt | WordOp::Gt | WordOp::Slt | WordOp::Eq | WordOp::Iszero
    ) {
        append(
            &mut sites,
            [
                s(3, S1, T2, destination),
                s(3, S1, ZERO, destination + 8),
                s(3, S1, ZERO, destination + 16),
                s(3, S1, ZERO, destination + 24),
            ],
        );
    }
    if destination == -64 {
        append(&mut sites, [i(0x13, 0, S1, S1, -32)]);
    }
    sites.push(Site::jal(words - 2, ZERO, next));
    sites.push(Site::jal(words - 1, ZERO, underflow));
    if sites.len() as u64 != words {
        return Err("incomplete word operation specification".to_owned());
    }
    image.verify_block(start, words, &sites)?;
    Ok(next)
}
