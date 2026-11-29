//! Audit probe: seeded differential generator. Runs Ferreth (rvemu) and direct
//! REVM Cancun on the same frames and emits JSON lines for oracle.py, which
//! adds an independent EVM model and an independent RV64 interpreter.
//!
//! Usage: ferreth-audit-differential <seed> <random_programs> > out.jsonl

use ferreth_compiler::{
    compiler::compile_evm_bytecode,
    orchestrator::execute_guest_evm_bytecode_with_initial_stack,
};
use revm::{
    bytecode::Bytecode,
    context_interface::host::DummyHost,
    interpreter::{
        instruction_table,
        instructions::gas_table_spec,
        interpreter::{EthInterpreter, ExtBytecode},
        InputsImpl, Interpreter, InterpreterAction, SharedMemory,
    },
    primitives::{hardfork::SpecId, Bytes, U256},
};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

fn boundary_word(rng: &mut Rng) -> [u8; 32] {
    let mut w = [0u8; 32];
    match rng.below(10) {
        0 => {}
        1 => w[31] = 1,
        2 => w = [0xff; 32],
        3 => w[0] = 0x80,
        4 => w[23..].copy_from_slice(&[0xff; 9]),
        5 => w[24..].copy_from_slice(&[0xff; 8]),
        6 => w[23] = 1,
        7 => {
            for l in 0..4 {
                let v: u64 = match rng.below(4) {
                    0 => 0,
                    1 => 1,
                    2 => u64::MAX,
                    _ => rng.next(),
                };
                w[l * 8..l * 8 + 8].copy_from_slice(&v.to_be_bytes());
            }
        }
        _ => {
            for chunk in w.chunks_mut(8) {
                chunk.copy_from_slice(&rng.next().to_be_bytes());
            }
        }
    }
    w
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn cost(op: u8) -> u64 {
    match op {
        0x00 => 0,
        0x50 | 0x5a => 2,
        _ => 3,
    }
}

struct Case {
    bytecode: Vec<u8>,
    gas: u64,
    init_stack: Vec<[u8; 32]>,
    kind: &'static str,
}

fn generate(rng: &mut Rng) -> Case {
    let depth0 = match rng.below(12) {
        0 => 1022 + rng.below(3) as usize,
        1 => 1,
        2 => 2,
        3 => 3,
        _ if rng.chance(60) => 0,
        _ => rng.below(8) as usize,
    };
    let init_stack: Vec<[u8; 32]> = (0..depth0).map(|_| boundary_word(rng)).collect();
    let mut depth = depth0 as i64;
    let mut code = Vec::new();
    let mut need = 0u64;
    let n = if rng.chance(5) { 40 + rng.below(80) } else { 1 + rng.below(24) };
    let valid_bias = rng.chance(85);
    for _ in 0..n {
        let mut candidates: Vec<u8> = vec![0x60, 0x7f, 0x5a, 0x80, 0x50, 0x01, 0x03];
        if valid_bias {
            candidates.retain(|&op| match op {
                0x60 | 0x7f | 0x5a => depth < 1024,
                0x80 => depth >= 1 && depth < 1024,
                0x50 => depth >= 1,
                _ => depth >= 2,
            });
        }
        if candidates.is_empty() {
            break;
        }
        let op = candidates[rng.below(candidates.len() as u64) as usize];
        code.push(op);
        need += cost(op);
        match op {
            0x60 => {
                code.push(rng.next() as u8);
                depth += 1;
            }
            0x7f => {
                code.extend_from_slice(&boundary_word(rng));
                depth += 1;
            }
            0x5a | 0x80 => depth += 1,
            _ => depth -= 1,
        }
    }
    if rng.chance(15) && !code.is_empty() {
        let cut = rng.below(code.len().min(33) as u64) as usize;
        code.truncate(code.len() - cut.max(1));
    }
    let mut kind = "random";
    if rng.chance(6) {
        code.push(0x00);
        for _ in 0..rng.below(4) {
            code.push(rng.next() as u8);
        }
        kind = "stop-tail";
    } else if rng.chance(4) && !code.is_empty() {
        let at = rng.below(code.len() as u64 + 1) as usize;
        let junk = [0x02u8, 0x5f, 0x61, 0x7e, 0x81, 0xfe, 0x56, 0x5b, 0xf3, 0xff]
            [rng.below(10) as usize];
        code.insert(at, junk);
        kind = "inject-unsupported";
    }
    let gas = match rng.below(14) {
        0 => 0,
        1 => need,
        2 => need.saturating_sub(1),
        3 => need + 1,
        4 | 5 => rng.below(need + 10),
        6 => u64::MAX,
        7 => 1 << 63,
        8 => (1 << 63) - 1,
        9 => (1u64 << 63).wrapping_add(need),
        10 => u64::MAX - 1,
        11 => need.saturating_sub(rng.below(4)),
        _ => 1_000_000,
    };
    Case { bytecode: code, gas, init_stack, kind }
}

fn directed() -> Vec<Case> {
    let mut v = Vec::new();
    let mut add = |kind, code: Vec<u8>, gas: u64, init: Vec<[u8; 32]>| {
        v.push(Case { bytecode: code, gas, init_stack: init, kind })
    };
    for n in [1022usize, 1023, 1024, 1025, 1026] {
        add("push1-fill", [0x60, 1].repeat(n), u64::MAX, vec![]);
        add("gas-fill", vec![0x5a; n], u64::MAX, vec![]);
    }
    let one = {
        let mut w = [0u8; 32];
        w[31] = 1;
        w
    };
    add("dup1-full", vec![0x80], u64::MAX, vec![one; 1024]);
    add("dup1-almost-full", vec![0x80], u64::MAX, vec![one; 1023]);
    add("push32-full", [vec![0x7f], vec![0u8; 32]].concat(), u64::MAX, vec![one; 1024]);
    add("pop-empty", vec![0x50], u64::MAX, vec![]);
    add("add-one", vec![0x60, 1, 0x01], u64::MAX, vec![]);
    add("sub-one", vec![0x60, 1, 0x03], u64::MAX, vec![]);
    add("oog-vs-underflow-pop", vec![0x50], 1, vec![]);
    add("oog-vs-underflow-add", vec![0x01], 2, vec![]);
    add("exact-gas-stop", vec![0x60, 1, 0x00], 3, vec![]);
    add("zero-gas-stop", vec![0x00], 0, vec![]);
    add("zero-gas-empty", vec![], 0, vec![]);
    add("gas-exact-2", vec![0x5a], 2, vec![]);
    add("gas-exact-1", vec![0x5a], 1, vec![]);
    add("gas-high-bit", vec![0x5a, 0x5a], 1 << 63, vec![]);
    add("gas-max", vec![0x5a, 0x60, 1, 0x5a], u64::MAX, vec![]);
    for len in 0..=33usize {
        let mut c = vec![0x7f];
        c.extend((0..len.min(32)).map(|i| 0xa0 + i as u8));
        add("push32-trunc", c, 100, vec![]);
    }
    add(
        "push32-embedded",
        [vec![0x7f], vec![0x01, 0x03, 0x00, 0x5a, 0x80, 0x50, 0x60, 0x7f].repeat(4)].concat(),
        100,
        vec![],
    );
    add("push1-embedded-stop", vec![0x60, 0x00, 0x00], 100, vec![]);
    add("push1-eof", vec![0x60], 100, vec![]);
    add("push1-eof-gas0", vec![0x60], 0, vec![]);
    v
}

fn run_revm(code: &[u8], init: &[[u8; 32]], gas: u64) -> String {
    let spec = SpecId::CANCUN;
    let mut interp = Interpreter::<EthInterpreter>::new(
        SharedMemory::new(),
        ExtBytecode::new(Bytecode::new_raw(Bytes::copy_from_slice(code))),
        InputsImpl::default(),
        false,
        spec,
        gas,
    );
    for w in init {
        if !interp.stack.push(U256::from_be_bytes(*w)) {
            return "{\"ok\":false,\"err\":\"seed overflow\"}".to_owned();
        }
    }
    let action = interp.run_plain(
        &instruction_table::<EthInterpreter, DummyHost>(),
        &gas_table_spec(spec),
        &mut DummyHost::new(spec),
    );
    let InterpreterAction::Return(raw) = action else {
        return format!("{{\"ok\":false,\"err\":\"{action:?}\"}}");
    };
    let stack: Vec<String> = interp
        .stack
        .data()
        .iter()
        .map(|w| format!("\"{:064x}\"", w))
        .collect();
    format!(
        "{{\"ok\":true,\"result\":\"{:?}\",\"raw_remaining\":\"{}\",\"stack\":[{}]}}",
        raw.result,
        raw.gas.remaining(),
        stack.join(",")
    )
}

fn run_ferreth(code: &[u8], init: &[[u8; 32]], gas: u64) -> (String, String, String) {
    let init: Vec<U256> = init.iter().map(|w| U256::from_be_bytes(*w)).collect();
    let (image, pubs) = match compile_evm_bytecode(code) {
        Ok(p) => (
            format!("\"{}\"", hex(p.machine_code())),
            format!(
                "[{}]",
                p.termination_entry_pcs()
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        ),
        Err(_) => ("null".to_owned(), "null".to_owned()),
    };
    let result = match std::panic::catch_unwind(|| {
        execute_guest_evm_bytecode_with_initial_stack(code, &init, gas)
    }) {
        Err(_) => "{\"ok\":false,\"err\":\"PANIC\"}".to_owned(),
        Ok(Err(e)) => format!("{{\"ok\":false,\"err\":{:?}}}", format!("{e:?}")),
        Ok(Ok(r)) => {
            let g = r.guest_result();
            let stack: Vec<String> = g.stack().iter().map(|w| format!("\"{:064x}\"", w)).collect();
            format!(
                "{{\"ok\":true,\"status\":\"{:?}\",\"exc\":{},\"remaining\":\"{}\",\"used\":\"{}\",\"steps\":{},\"stack\":[{}]}}",
                g.status(),
                g.exception_code(),
                g.remaining_gas(),
                g.gas_used(),
                r.instruction_metrics().total(),
                stack.join(",")
            )
        }
    };
    (result, image, pubs)
}

fn leak_probe() {
    // F-0xx witness: each RvemuExecutor::new() spawns a never-terminating rvemu UART
    // stdin-reader thread, so one process can only run a bounded number of frames.
    use ferreth_compiler::orchestrator::execute_guest_evm_bytecode;
    std::panic::set_hook(Box::new(|info| eprintln!("LEAK-PANIC {info}")));
    for i in 0u64.. {
        match std::panic::catch_unwind(|| execute_guest_evm_bytecode(&[], 0)) {
            Ok(Ok(_)) => {}
            Ok(Err(e)) => {
                println!("LEAK iteration {i}: host error {e}");
                return;
            }
            Err(_) => {
                println!("LEAK iteration {i}: PANIC (std::thread spawn failure inside Emulator::new)");
                return;
            }
        }
        if i % 500 == 0 {
            println!("LEAK ok iteration {i}");
        }
    }
}

/// Bytecode made of `n` repetitions of a kind (mixed = fixed rotating pattern).
fn cap_program(kind: &str, n: usize) -> Vec<u8> {
    let p32 = |i: usize| {
        let mut v = vec![0x7f];
        v.extend((0..32).map(|j| (i * 31 + j * 7) as u8));
        v
    };
    let mut out = Vec::new();
    for i in 0..n {
        match kind {
            "push1" => out.extend([0x60, i as u8]),
            "push32" => out.extend(p32(i)),
            "add" => out.push(0x01),
            "sub" => out.push(0x03),
            "dup1" => out.push(0x80),
            "pop" => out.push(0x50),
            "gas" => out.push(0x5a),
            "mixed" => match i % 7 {
                0 => out.extend([0x60, i as u8]),
                1 => out.extend(p32(i)),
                2 => out.push(0x80),
                3 => out.push(0x01),
                4 => out.push(0x5a),
                5 => out.push(0x03),
                _ => out.push(0x50),
            },
            _ => panic!("kind"),
        }
    }
    out
}

fn cap_probe(args: &[String]) {
    // cap <kind> <n>            : compile n repetitions, print size/time
    // cap <kind> max            : binary-search the largest compilable n
    let kind = args[2].as_str();
    let try_n = |n: usize| {
        let code = cap_program(kind, n);
        let t = std::time::Instant::now();
        let r = compile_evm_bytecode(&code);
        let ms = t.elapsed().as_millis();
        (code.len(), r.map(|p| p.machine_code().len()).map_err(|e| e.to_string()), ms)
    };
    if args[3] == "max" {
        let (mut lo, mut hi) = (1usize, 400_000usize);
        while lo < hi {
            let mid = (lo + hi + 1) / 2;
            if try_n(mid).1.is_ok() {
                lo = mid
            } else {
                hi = mid - 1
            }
        }
        let (blen, ok, ms) = try_n(lo);
        let (blen2, bad, _) = try_n(lo + 1);
        println!(
            "CAP {kind}: max_n={lo} bytecode_bytes={blen} image_bytes={:?} compile_ms={ms} | n+1: bytecode_bytes={blen2} err={}",
            ok.unwrap(),
            bad.unwrap_err()
        );
    } else {
        let n: usize = args[3].parse().unwrap();
        let (blen, r, ms) = try_n(n);
        match r {
            Ok(b) => println!("CAP {kind} n={n} bytecode_bytes={blen} image_bytes={b} compile_ms={ms}"),
            Err(e) => println!("CAP {kind} n={n} bytecode_bytes={blen} ERR {e} compile_ms={ms}"),
        }
    }
}

/// Panic search: random byte strings over the full byte alphabet through the
/// public decode/disassemble/compile APIs (no execution).
fn fuzz_probe(args: &[String]) {
    use ferreth_compiler::{decode, disassembler::disassemble};
    let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let n: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(100_000);
    let mut rng = Rng(seed);
    std::panic::set_hook(Box::new(|_| {}));
    let (mut ok, mut decode_err, mut compile_err, mut panics) = (0u64, 0u64, 0u64, 0u64);
    // Supported-alphabet bias: half the bytes come from the admitted opcode set.
    let alphabet = [0x00u8, 0x01, 0x03, 0x50, 0x5a, 0x60, 0x7f, 0x80];
    for i in 0..n {
        let len = rng.below(70) as usize;
        let code: Vec<u8> = (0..len)
            .map(|_| if rng.chance(70) { alphabet[rng.below(8) as usize] } else { rng.next() as u8 })
            .collect();
        let r = std::panic::catch_unwind(|| {
            let _ = disassemble(&code);
            let d = decode(&code).is_ok();
            (d, compile_evm_bytecode(&code).is_ok())
        });
        match r {
            Err(_) => {
                panics += 1;
                println!("FUZZ PANIC case {i}: {}", hex(&code));
            }
            Ok((true, true)) => ok += 1,
            Ok((false, _)) => decode_err += 1,
            Ok((true, false)) => compile_err += 1,
        }
    }
    println!("FUZZ seed={seed} cases={n} compiled_ok={ok} decode_err={decode_err} compile_err_after_decode={compile_err} panics={panics}");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("fuzz") {
        return fuzz_probe(&args);
    }
    if args.get(1).map(String::as_str) == Some("leak") {
        return leak_probe();
    }
    if args.get(1).map(String::as_str) == Some("cap") {
        return cap_probe(&args);
    }
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let count: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1000);
    let start: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
    let end: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(usize::MAX);
    std::panic::set_hook(Box::new(|info| {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static SEEN: AtomicUsize = AtomicUsize::new(0);
        if SEEN.fetch_add(1, Ordering::Relaxed) < 3 {
            eprintln!("PANIC-INFO {info}");
        }
    }));
    let mut rng = Rng(seed);
    let mut cases = directed();
    for _ in 0..count {
        cases.push(generate(&mut rng));
    }
    for (id, c) in cases.iter().enumerate() {
        if id < start || id >= end {
            continue;
        }
        let (ferreth, image, pubs) = run_ferreth(&c.bytecode, &c.init_stack, c.gas);
        // REVM runs only on admitted frames: DummyHost does not implement every
        // opcode that an injected unsupported byte can reach (REVM panics).
        let revm = if image == "null" {
            "{\"ok\":false,\"err\":\"skipped: not admitted\"}".to_owned()
        } else {
            run_revm(&c.bytecode, &c.init_stack, c.gas)
        };
        let init: Vec<String> = c.init_stack.iter().map(|w| format!("\"{}\"", hex(w))).collect();
        println!(
            "{{\"id\":{id},\"kind\":\"{}\",\"seed\":{seed},\"bytecode\":\"{}\",\"gas\":\"{}\",\"init\":[{}],\"ferreth\":{ferreth},\"revm\":{revm},\"image\":{image},\"pubs\":{pubs}}}",
            c.kind,
            hex(&c.bytecode),
            c.gas,
            init.join(",")
        );
    }
}
