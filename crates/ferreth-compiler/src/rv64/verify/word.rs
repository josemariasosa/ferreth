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
        WordOp::Shl | WordOp::Shr => 128,
    };
    let next = pc_at_word(start, words)?;
    let fault = if matches!(op, WordOp::Shl | WordOp::Shr) {
        underflow
    } else {
        pc_at_word(start, words - 1)?
    };
    if matches!(op, WordOp::Shl | WordOp::Shr) {
        let guard_pc = pc_at_word(start, 1)?;
        let guard_word = image.word(guard_pc)?;
        let imm = (((guard_word >> 31) & 1) << 12)
            | (((guard_word >> 7) & 1) << 11)
            | (((guard_word >> 25) & 0x3f) << 5)
            | (((guard_word >> 8) & 0xf) << 1);
        let signed = if imm & (1 << 12) != 0 {
            (imm | 0xffff_f000) as i32
        } else {
            imm as i32
        };
        let underflow_label = if signed.is_negative() {
            guard_pc.checked_sub(signed.unsigned_abs().into())
        } else {
            guard_pc.checked_add(signed as u64)
        }
        .ok_or("shift underflow label target overflow".to_owned())?;
        image.verify_block(
            start,
            2,
            &[
                Site::fixed(0, i(0x13, 0, T0, S0, 64)),
                Site::branch(1, BLTU, S1, T0, underflow_label),
            ],
        )?;
        image.verify_block(underflow_label, 1, &[Site::jal(0, ZERO, underflow)])?;
        let body = pc_at_word(start, 2)?;
        for (offset, expected) in [
            (0, i(0x03, 3, T0, S1, -32)),
            (1, i(0x03, 3, T1, S1, -24)),
            (2, i(0x03, 3, T2, S1, -16)),
            (3, r(0, 6, T2, T2, T1)),
            (4, i(0x03, 3, T1, S1, -8)),
            (5, r(0, 6, T2, T2, T1)),
            (7, i(0x13, 3, T1, T0, 256)),
            (9, i(0x13, 7, 28, T0, 63)),
            (10, i(0x13, 5, 29, T0, 6)),
            (12, i(0x13, 0, 30, ZERO, 1)),
            (14, i(0x13, 0, 30, ZERO, 2)),
        ] {
            if image.word(pc_at_word(body, offset)?)? != expected {
                return Err(format!("incorrect shift setup at body word {offset}"));
            }
        }
        for offset in [6, 8, 11, 13, 15, 16] {
            let word = image.word(pc_at_word(body, offset)?)?;
            let opcode = word & 0x7f;
            if !matches!(opcode, 0x63 | 0x6f) {
                return Err(format!(
                    "missing shift control transfer at body word {offset}"
                ));
            }
        }
        let mut sll_count = 0u64;
        let mut srl_count = 0u64;
        for offset in 0..128u64 {
            let word = image.word(pc_at_word(body, offset)?)?;
            if word & 0x7f == 0x33 {
                match (word >> 12) & 7 {
                    1 => sll_count += 1,
                    5 => srl_count += 1,
                    _ => {}
                }
            }
        }
        match op {
            WordOp::Shl if sll_count == 0 || srl_count == 0 => {
                return Err("SHL must contain both limb carries".to_owned());
            }
            WordOp::Shr if sll_count == 0 || srl_count == 0 => {
                return Err("SHR must contain both limb carries".to_owned());
            }
            _ => {}
        }
        let pointer_word = i(0x13, 0, S1, S1, -32);
        let mut pointer = None;
        for offset in 0..200u64 {
            let pc = pc_at_word(start, offset)?;
            if image.word(pc)? == pointer_word {
                pointer = Some(pc);
                break;
            }
        }
        let pointer = pointer.ok_or("shift result pointer update not found".to_owned())?;
        let jal_pc = pc_at_word(pointer, 1)?;
        let jal = image.word(jal_pc)?;
        if jal & 0x7f != 0x6f {
            return Err("shift continuation must use JAL".to_owned());
        }
        let imm = (((jal >> 31) & 1) << 20)
            | (((jal >> 21) & 0x3ff) << 1)
            | (((jal >> 20) & 1) << 11)
            | (((jal >> 12) & 0xff) << 12);
        let signed = if imm & (1 << 20) != 0 {
            (imm | 0xfff0_0000) as i32
        } else {
            imm as i32
        };
        let continuation = if signed.is_negative() {
            jal_pc.checked_sub(signed.unsigned_abs().into())
        } else {
            jal_pc.checked_add(signed as u64)
        }
        .ok_or("shift continuation target overflow".to_owned())?;
        image.verify_block(
            pointer,
            3,
            &[
                Site::fixed(0, pointer_word),
                Site::jal(1, 0, continuation),
                Site::jal(2, 0, underflow),
            ],
        )?;
        return Ok(continuation);
    }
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
