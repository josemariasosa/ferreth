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
    if matches!(op, WordOp::Shl | WordOp::Shr) {
        return verify_shift(image, start, op, underflow);
    }
    // Count every post-charge word, including the two outgoing transfers.
    let words = match op {
        WordOp::Lt | WordOp::Gt | WordOp::Slt => 24,
        WordOp::Eq => 27,
        WordOp::Iszero => 17,
        WordOp::And | WordOp::Or => 21,
        WordOp::Not => 15,
        WordOp::Shl | WordOp::Shr => unreachable!(),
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
        WordOp::Shl | WordOp::Shr => unreachable!(),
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

// The shift count A is at s1-32 and the value B at s1-64. With little-endian
// limbs B[i], q=A/64 and b=A%64, the result limb i uses source j=i-q
// (SHL) or j=i+q (SHR). For b>0 it also uses j-1 or j+1, respectively,
// shifted in the opposite direction by 64-b. Out-of-range limbs are zero.
// Traversing destinations from the displaced end preserves unread B limbs.
//
// Post-charge word indices, derived from two guard words, 17 dispatch
// words, and four cases. Case q has 4-q valid primary limbs, 3-q carries
// and q absent limbs. Its length is:
//   1 (b guard) + (8-q) (whole-limb copy) + 1 (jump)
//   + 2 (complement) + (21-4*q) (bit body) + 1 (jump).
// The five-word saturation path and three-word epilogue follow.
// All PCs are relative to this occurrence; none come from image contents
// or emitter declarations.
fn verify_shift(image: &Image<'_>, start: u64, op: WordOp, underflow: u64) -> Result<u64, String> {
    const Q_ENTRY: [u64; 4] = [19, 53, 82, 106];
    const BIT_ENTRY: [u64; 4] = [29, 62, 90, 113];
    const SATURATE: u64 = 125;
    const JOIN: u64 = 130;
    const FAULT: u64 = 132;
    const WORDS: u64 = 133;
    const T3: u32 = 28;
    const T4: u32 = 29;
    const T5: u32 = 30;
    const T6: u32 = 31;

    let pc = |index| pc_at_word(start, index);
    let next = pc(WORDS)?;
    let mut sites = Vec::with_capacity(WORDS as usize);
    append(&mut sites, [i(0x13, 0, T0, S0, 64)]);
    sites.push(Site::branch(1, BLTU, S1, T0, pc(FAULT)?));
    append(
        &mut sites,
        [
            i(0x03, 3, T0, S1, -32),
            i(0x03, 3, T1, S1, -24),
            i(0x03, 3, T2, S1, -16),
            r(0, 6, T2, T2, T1),
            i(0x03, 3, T1, S1, -8),
            r(0, 6, T2, T2, T1),
        ],
    );
    sites.push(Site::branch(8, 1, T2, ZERO, pc(SATURATE)?));
    append(&mut sites, [i(0x13, 3, T1, T0, 256)]);
    sites.push(Site::branch(10, 0, T1, ZERO, pc(SATURATE)?));
    append(&mut sites, [i(0x13, 7, T3, T0, 63), i(0x13, 5, T4, T0, 6)]);
    sites.push(Site::branch(13, 0, T4, ZERO, pc(Q_ENTRY[0])?));
    append(&mut sites, [i(0x13, 0, T5, ZERO, 1)]);
    sites.push(Site::branch(15, 0, T4, T5, pc(Q_ENTRY[1])?));
    append(&mut sites, [i(0x13, 0, T5, ZERO, 2)]);
    sites.push(Site::branch(17, 0, T4, T5, pc(Q_ENTRY[2])?));
    sites.push(Site::jal(18, ZERO, pc(Q_ENTRY[3])?));

    let left = op == WordOp::Shl;
    let (primary, carry, step) = if left { (1, 5, -1) } else { (5, 1, 1) };
    let offset = |limb: i32| -64 + 8 * limb;
    let load = |register, limb| i(0x03, 3, register, S1, offset(limb));
    let store = |register, limb| s(3, S1, register, offset(limb));
    let valid = |limb| (0..4).contains(&limb);

    for q in 0..4 {
        if sites.len() as u64 != Q_ENTRY[q] {
            return Err("incorrect shift case specification".to_owned());
        }
        sites.push(Site::branch(Q_ENTRY[q], 1, T3, ZERO, pc(BIT_ENTRY[q])?));

        // Whole-limb moves. A separate path is essential because an RV64
        // register shift by 64 would actually shift by zero.
        for position in 0..4 {
            let dest = if left { 3 - position } else { position };
            let src = dest + step * q as i32;
            let value = if valid(src) {
                append(&mut sites, [load(T0, src)]);
                T0
            } else {
                ZERO
            };
            append(&mut sites, [store(value, dest)]);
        }
        sites.push(Site::jal(sites.len() as u64, ZERO, pc(JOIN)?));

        if sites.len() as u64 != BIT_ENTRY[q] {
            return Err("incorrect shift bit-path specification".to_owned());
        }
        append(
            &mut sites,
            [i(0x13, 0, T6, ZERO, 64), r(0x20, 0, T6, T6, T3)],
        );
        for position in 0..4 {
            let dest = if left { 3 - position } else { position };
            let src = dest + step * q as i32;
            if valid(src) {
                append(&mut sites, [load(T0, src), r(0, primary, T0, T0, T3)]);
                if valid(src + step) {
                    append(
                        &mut sites,
                        [
                            load(T1, src + step),
                            r(0, carry, T1, T1, T6),
                            r(0, 6, T0, T0, T1),
                        ],
                    );
                }
            } else {
                append(&mut sites, [i(0x13, 0, T0, ZERO, 0)]);
            }
            append(&mut sites, [store(T0, dest)]);
        }
        sites.push(Site::jal(sites.len() as u64, ZERO, pc(JOIN)?));
    }
    if sites.len() as u64 != SATURATE {
        return Err("incorrect shift saturation specification".to_owned());
    }
    append(&mut sites, (0..4).map(|limb| store(ZERO, limb)));
    sites.push(Site::jal(sites.len() as u64, ZERO, pc(JOIN)?));
    append(&mut sites, [i(0x13, 0, S1, S1, -32)]);
    sites.push(Site::jal(JOIN + 1, ZERO, next));
    sites.push(Site::jal(FAULT, ZERO, underflow));

    if sites.len() as u64 != WORDS {
        return Err("incomplete shift specification".to_owned());
    }
    image.verify_block(start, WORDS, &sites)?;
    Ok(next)
}
