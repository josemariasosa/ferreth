//! Audit probe: which single-word corruptions do Ferreth's two production
//! verifier layers accept? Installed by run.sh into a THROWAWAY COPY of
//! ferreth-compiler as a child of `compiler::symbolic` (so it can reach the
//! private composer items). It never touches the repository sources.
//!
//! For every instruction word before the end of the image, two mutants are
//! built: (N) the word replaced by `addi x0,x0,0`, (F) bit 20 flipped
//! (low bit of the I-immediate / rs2). Each mutant is checked with exactly the
//! production calls made by `verified_program`: `verify_declared_transfers`
//! then `verify_final_image`. A mutant is "ACCEPTED" if both return Ok.

use super::*;
use crate::rv64::{
    executor::{IntegerRegister, Rv64Executor, RvemuExecutor},
    guest::{initialize_guest_state, read_guest_result},
    memory::EXIT_PC,
};

use std::collections::BTreeMap;

const NOP: u32 = 0x0000_0013;

fn verify_bytes(
    fragments: &[SymbolicFragment],
    publishers: &[PublisherRole],
    image: &AssemblyResult,
    bytes: &[u8],
) -> Result<(), String> {
    let publisher_pcs: Vec<u64> = publishers
        .iter()
        .map(|role| image.label_address(role.label()).unwrap())
        .collect();
    let publisher_pc = |role: PublisherRole| {
        publisher_pcs[publishers.iter().position(|c| *c == role).unwrap()]
    };
    let normal_pc = publisher_pc(PublisherRole::Normal);
    let mut fragment_end = normal_pc;
    let mut declarations = Vec::new();
    for fragment in fragments.iter().rev() {
        let entry_pc = image.label_address(&fragment.entry_symbol).unwrap();
        for d in &fragment.local_transfers {
            declarations.push(DeclaredTransfer {
                site_pc: transfer_site_pc(entry_pc, fragment_end, d.site_word).unwrap(),
                target_pc: image.label_address(&d.target_symbol).unwrap(),
                kind: d.kind,
            });
        }
        for d in &fragment.external_references {
            declarations.push(DeclaredTransfer {
                site_pc: transfer_site_pc(entry_pc, fragment_end, d.site_word).unwrap(),
                target_pc: publisher_pc(d.role),
                kind: d.kind,
            });
        }
        fragment_end = entry_pc;
    }
    verify_declared_transfers(bytes, normal_pc, &declarations)?;
    use PublisherRole::{Normal, OutOfGas, Overflow, Underflow};
    let layout = match publishers {
        [Normal] => PublisherLayout::Symbolic,
        [Normal, Underflow, OutOfGas] => PublisherLayout::SymbolicNormalUnderflowOutOfGas,
        [Normal, Overflow, OutOfGas] => PublisherLayout::SymbolicNormalOverflowOutOfGas,
        [Normal, Underflow, Overflow, OutOfGas] => {
            PublisherLayout::SymbolicNormalUnderflowOverflowOutOfGas
        }
        _ => unreachable!(),
    };
    verify_final_image(
        bytes,
        fragments.iter().map(|f| f.fixed_layout),
        layout,
        &publisher_pcs,
    )
}

fn word(bytes: &[u8], index: usize) -> u32 {
    u32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap())
}

fn set(bytes: &mut [u8], index: usize, value: u32) {
    bytes[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
}

fn kind(entry: &str) -> &str {
    let stem = entry.trim_start_matches("guest_");
    stem.rsplit_once('_').map_or(stem, |(k, _)| k)
}

/// Execute raw machine code under the production host ABI; return
/// (status, exception, stack, remaining).
fn run(bytes: &[u8], pcs: &[u64], gas: u64) -> String {
    let mut ex = RvemuExecutor::new().unwrap();
    ex.load_code(bytes).unwrap();
    ex.write_memory(EXIT_PC, &0x0010_0073u32.to_le_bytes()).unwrap();
    initialize_guest_state(&mut ex, gas).unwrap();
    let body = ex.execute_until(ENTRY_PC, pcs, bytes.len() as u64 / 4);
    let body = match body {
        Ok(b) => b,
        Err(e) => return format!("host-error {e}"),
    };
    let term = match ex.execute(body.exit_pc, EXIT_PC, bytes.len() as u64 / 4) {
        Ok(t) => t,
        Err(e) => return format!("host-error {e}"),
    };
    let _ = IntegerRegister::ZERO;
    match read_guest_result(&mut ex, &term, gas) {
        Ok(r) => format!(
            "{:?} exc={} stack={:?} remaining={}",
            r.status(),
            r.exception_code(),
            r.stack().iter().map(|w| format!("{w:#x}")).collect::<Vec<_>>(),
            r.remaining_gas()
        ),
        Err(e) => format!("host-error {e}"),
    }
}

#[test]
#[ignore = "audit probe; run via research/audits/v0.2.0/probes/verifier-coverage/run.sh"]
fn verifier_single_word_corruption_sweep() {
    let mut push32 = vec![0x60, 0x07, 0x7f];
    push32.extend((1..=32u8).map(|b| b.wrapping_mul(7)));
    // One of every fragment kind, in a fixed order.
    let mut bytecode = push32;
    bytecode.extend([0x80, 0x50, 0x5a, 0x01, 0x03, 0x00]);
    let fragments = lower(&bytecode).unwrap();
    let publishers = publisher_inventory(&fragments);
    let source = emit(&fragments, &publishers);
    let image = assemble_image(&source).unwrap();
    let original = image.bytes().to_vec();
    verify_bytes(&fragments, &publishers, &image, &original).expect("baseline must verify");
    let total_words = original.len() / 4;

    // Owner of each word: fragment entry symbol or publisher label.
    let mut owners: Vec<(u64, String)> = fragments
        .iter()
        .map(|f| (image.label_address(&f.entry_symbol).unwrap(), f.entry_symbol.clone()))
        .collect();
    owners.extend(
        publishers
            .iter()
            .map(|r| (image.label_address(r.label()).unwrap(), r.label().to_owned())),
    );
    owners.sort();
    let owner_of = |w: usize| {
        let pc = ENTRY_PC + w as u64 * 4;
        owners.iter().rev().find(|(p, _)| *p <= pc).unwrap().clone()
    };

    println!("PROBE bytecode={}", bytecode.iter().map(|b| format!("{b:02x}")).collect::<String>());
    println!("PROBE words={total_words}");
    // (kind) -> (total words, nop-accepted, flip-accepted)
    let mut summary: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    for w in 0..total_words {
        let (entry_pc, name) = owner_of(w);
        let rel = (ENTRY_PC + w as u64 * 4 - entry_pc) / 4;
        let k = kind(&name).to_owned();
        let orig = word(&original, w);
        let mut verdicts = [false; 2];
        for (m, mutant_word) in [NOP, orig ^ 0x0010_0000].into_iter().enumerate() {
            if mutant_word == orig {
                continue;
            }
            let mut bytes = original.clone();
            set(&mut bytes, w, mutant_word);
            verdicts[m] = verify_bytes(&fragments, &publishers, &image, &bytes).is_ok();
        }
        let e = summary.entry(k.clone()).or_default();
        e.0 += 1;
        e.1 += verdicts[0] as usize;
        e.2 += verdicts[1] as usize;
        println!(
            "WORD {name} +{rel:>3} orig={orig:#010x} nop={} flip={}",
            if verdicts[0] { "ACCEPTED" } else { "rejected" },
            if verdicts[1] { "ACCEPTED" } else { "rejected" },
        );
    }
    println!("SUMMARY kind total nop_accepted flip_accepted");
    for (k, (t, n, f)) in &summary {
        println!("SUMMARY {k} {t} {n} {f}");
    }

    // Semantic witnesses: verifier-accepted mutants that compute wrong results.
    // Each witness is built on a minimal dedicated program.
    println!("WITNESS (stack printed bottom..top; each mutant verified with both production layers)");
    witness("W1 PUSH1 immediate 7->6", &[0x60, 0x07], 0x0000_0293 | (7 << 20), 0x0000_0293 | (6 << 20));
    witness("W2 DUP1 wrong source limb", &[0x60, 0x07, 0x80], 0xfe04_b303, 0xfe84_b303);
    witness("W3 PUSH1 drops s1 increment", &[0x60, 0x07, 0x60, 0x08], 0x0204_8493, NOP);
    witness_nth("W4 DUP1 drops s1 increment (second occurrence)", &[0x60, 0x07, 0x80], 0x0204_8493, NOP, 1);
    // Control: the same class of mutation in PUSH32 is rejected.
    let mut p32 = vec![0x7f];
    p32.extend([0xaa; 32]);
    witness("C1 PUSH32 drops s1 increment (control)", &p32, 0x0204_8493, NOP);
}

fn witness(label: &str, bytecode: &[u8], from: u32, to: u32) {
    witness_nth(label, bytecode, from, to, 0)
}

fn witness_nth(label: &str, bytecode: &[u8], from: u32, to: u32, nth: usize) {
    let fragments = lower(bytecode).unwrap();
    let publishers = publisher_inventory(&fragments);
    let image = assemble_image(&emit(&fragments, &publishers)).unwrap();
    let original = image.bytes().to_vec();
    let pcs: Vec<u64> = publishers
        .iter()
        .map(|r| image.label_address(r.label()).unwrap())
        .collect();
    let words = original.len() / 4;
    let w = (0..words).filter(|&w| word(&original, w) == from).nth(nth).expect("target word");
    let mut bytes = original.clone();
    set(&mut bytes, w, to);
    let accepted = verify_bytes(&fragments, &publishers, &image, &bytes).is_ok();
    println!("WITNESS {label}");
    println!("WITNESS   bytecode={}", bytecode.iter().map(|b| format!("{b:02x}")).collect::<String>());
    println!("WITNESS   original : {}", run(&original, &pcs, 1_000_000));
    println!("WITNESS   mutant   : verifier_accepts={accepted} {}", run(&bytes, &pcs, 1_000_000));
}
