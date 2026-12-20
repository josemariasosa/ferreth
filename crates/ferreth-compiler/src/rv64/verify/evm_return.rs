//! Independent word, successor, and result-register contract for RETURN.
use super::{
    mstore::{append, constant, cost, i, r, s},
    pc_at_word, Image, Site, BGEU, BLTU, S0, S1, T0, ZERO,
};
use crate::rv64::memory::MAX_AFFORDABLE_MEMORY_WORDS;

const META: u32 = 6;
const BOUND: u32 = 7;
const OFFSET: u32 = 10;
const TARGET: u32 = 11;
const ACTIVE: u32 = 12;
const DELTA: u32 = 13;
const SCRATCH: u32 = 14;
const LENGTH: u32 = 17;

pub(super) fn verify_body(
    image: &Image<'_>,
    start: u64,
    underflow: u64,
    oog: u64,
    resource: u64,
    return_pc: u64,
) -> Result<u64, String> {
    let pc = |word| pc_at_word(start, word);
    let mut sites = Vec::with_capacity(69);
    append(&mut sites, [i(0x13, 0, BOUND, S0, 64)]);
    sites.push(Site::branch(1, BLTU, S1, BOUND, pc(66)?));

    // An all-zero length reaches the empty edge before any offset load.
    append(&mut sites, [i(0x03, 3, LENGTH, S1, -64)]);
    append(&mut sites, upper_limbs(-56));
    sites.push(Site::branch(8, 1, SCRATCH, ZERO, pc(67)?));
    sites.push(Site::branch(9, 0, LENGTH, ZERO, pc(63)?));
    append(&mut sites, upper_limbs(-24));
    sites.push(Site::branch(15, 1, SCRATCH, ZERO, pc(67)?));
    append(&mut sites, [i(0x03, 3, OFFSET, S1, -32)]);
    constant(&mut sites, 32 * MAX_AFFORDABLE_MEMORY_WORDS, 33);
    sites.push(Site::branch(24, BLTU, BOUND, LENGTH, pc(67)?));
    append(&mut sites, [r(0x20, 0, BOUND, BOUND, LENGTH)]);
    sites.push(Site::branch(26, BLTU, BOUND, OFFSET, pc(67)?));
    append(
        &mut sites,
        [
            r(0, 0, TARGET, OFFSET, LENGTH),
            i(0x13, 0, TARGET, TARGET, 31),
            i(0x13, 5, TARGET, TARGET, 5),
            i(0x13, 0, META, S0, -2048),
            i(0x13, 0, META, META, -2048),
            i(0x03, 3, ACTIVE, META, 56),
            i(0x13, 0, DELTA, ZERO, 0),
        ],
    );
    sites.push(Site::branch(34, BGEU, ACTIVE, TARGET, pc(55)?));
    append(&mut sites, cost(TARGET, DELTA));
    append(&mut sites, cost(ACTIVE, SCRATCH));
    append(
        &mut sites,
        [r(0x20, 0, DELTA, DELTA, SCRATCH), i(0x03, 3, T0, META, 32)],
    );
    sites.push(Site::branch(53, BLTU, T0, DELTA, pc(67)?));
    sites.push(Site::jal(54, ZERO, pc(56)?));
    append(
        &mut sites,
        [
            i(0x13, 0, TARGET, ACTIVE, 0),
            i(0x03, 3, BOUND, META, 168), // ld t2, 0xa8(t1): runtime available_memory_words
        ],
    );
    sites.push(Site::branch(57, BLTU, BOUND, TARGET, pc(68)?));
    sites.push(Site::branch(58, 0, DELTA, ZERO, pc(64)?));
    append(
        &mut sites,
        [
            r(0x20, 0, T0, T0, DELTA),
            s(3, META, T0, 32),
            s(3, META, TARGET, 56),
        ],
    );
    sites.push(Site::jal(62, ZERO, pc(64)?));
    append(
        &mut sites,
        [i(0x13, 0, OFFSET, ZERO, 0), i(0x13, 0, S1, S1, -64)],
    );
    sites.extend([
        Site::jal(65, ZERO, return_pc),
        Site::jal(66, ZERO, underflow),
        Site::jal(67, ZERO, oog),
        Site::jal(68, ZERO, resource),
    ]);
    if sites.len() != 69 {
        return Err("incomplete RETURN word specification".to_owned());
    }
    image.verify_block(start, 69, &sites)?;
    pc(69)
}

fn upper_limbs(first: i32) -> [u32; 5] {
    [
        i(0x03, 3, SCRATCH, S1, first),
        i(0x03, 3, 15, S1, first + 8),
        i(0x03, 3, 16, S1, first + 16),
        r(0, 6, SCRATCH, SCRATCH, 15),
        r(0, 6, SCRATCH, SCRATCH, 16),
    ]
}
