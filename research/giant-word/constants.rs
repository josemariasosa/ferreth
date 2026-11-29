use asm_rs::{Arch, AsmError, Assembler, AssemblyResult};
use rvemu::emulator::Emulator;

pub const BASE: u64 = 0x8000_0000;

pub fn assemble(source: &str) -> Result<AssemblyResult, AsmError> {
    let mut assembler = Assembler::new(Arch::Rv64);
    assembler.base_address(BASE).emit(source)?;
    assembler.finish()
}

// Candidate C always appends five 11-bit chunks to a 9-bit head.
// Candidate B skips leading zero chunks and omits zero additions.
pub fn explicit(value: u64, fixed: bool) -> Vec<String> {
    let chunks: Vec<_> = (0..=5).rev().map(|i| (value >> (i * 11)) & 2047).collect();
    let head = if fixed {
        0
    } else {
        chunks.iter().position(|&chunk| chunk != 0).unwrap_or(5)
    };
    let mut source = vec![format!("addi t0, zero, {}", chunks[head])];
    for &chunk in &chunks[head + 1..] {
        source.push("slli t0, t0, 11".into());
        if fixed || chunk != 0 {
            source.push(format!("addi t0, t0, {chunk}"));
        }
    }
    source
}

// Evaluate raw RV64I encodings. This code receives only words, never
// assembler source, chunks, intended values or assembler relocations.
fn evaluate(words: &[u32]) -> (u64, Vec<String>) {
    let mut registers = [0u64; 32];
    registers[5] = 0xfeed_face_dead_beef;
    let mut steps = Vec::new();
    for &word in words {
        let rd = ((word >> 7) & 31) as usize;
        let rs = ((word >> 15) & 31) as usize;
        let funct3 = (word >> 12) & 7;
        let imm = (word as i32) >> 20;
        let (value, description) = match (word & 127, funct3) {
            (0x37, _) => {
                let upper = ((word & 0xffff_f000) as i32) as i64;
                (
                    upper as u64,
                    format!("LUI x{rd},sext32({:#010x})", word & 0xffff_f000),
                )
            }
            (0x13, 0) => (
                registers[rs].wrapping_add(imm as u64),
                format!("ADDI x{rd},x{rs},{imm}"),
            ),
            (0x13, 1) if word >> 26 == 0 => {
                let shift = (word >> 20) & 63;
                (registers[rs] << shift, format!("SLLI x{rd},x{rs},{shift}"))
            }
            _ => panic!("unexpected word {word:08x}"),
        };
        assert_eq!(rd, 5);
        registers[rd] = value;
        steps.push(format!("{description}=>{value:016x}"));
    }
    (registers[5], steps)
}

fn runtime(bytes: Vec<u8>, words: &[u32], emulator: &mut Emulator) -> u64 {
    emulator.initialize_dram(bytes);
    emulator.initialize_pc(BASE);
    emulator.cpu.xregs.write(5, 0xfeed_face_dead_beef);
    for &word in words {
        assert_eq!(emulator.cpu.execute().unwrap(), u64::from(word));
    }
    assert_eq!(emulator.cpu.pc, BASE + 4 * words.len() as u64);
    emulator.cpu.xregs.read(5)
}

pub fn run() {
    let cases = [
        0,
        1,
        0x7fe,
        0x7ff,
        0x800,
        0x801,
        (-2047i64) as u64,
        (-2048i64) as u64,
        (-2049i64) as u64,
        0xffff_ffff_7fff_ffff,
        0xffff_ffff_8000_0000,
        0xffff_ffff_8000_0001,
        0x7fff_f7ff,
        0x7fff_f800,
        0x7fff_f801,
        0x7fff_ffff,
        0x8000_0000,
        0x8000_0001,
        0xffff_ffff,
        0x1_0000_0000,
        0x7fff_f7ff_0000,
        0x7fff_f800_0000,
        0x7fff_f801_0001,
        0x7fff_f800_0000_0000,
        0x7fff_ffff_ffff_ffff,
        0x8000_0000_0000_0000,
        0x8000_0000_0000_0001,
        u64::MAX,
        0xaaaa_aaaa_aaaa_aaaa,
        0x5555_5555_5555_5555,
        0x0123_4567_89ab_cdef,
    ];
    let mut emulator = Emulator::new();
    let mut random = 0x243f_6a88_85a3_08d3u64;
    let random_values = (0..32).map(|_| {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random
    });
    let mut failures = [0; 3];
    let mut width = [(usize::MAX, 0usize, 0usize); 3];
    println!(
        "id\tstrategy\tintended_u64_hex\tsource_semicolon_separated\twords_in_pc_order_hex\tindependent_steps\tdecoded_u64_hex\trvemu_u64_hex\twords"
    );
    for (index, expected) in cases.into_iter().chain(random_values).enumerate() {
        let mut strategies = vec![
            ("li-hex", vec![format!("li t0, 0x{expected:016x}")]),
            ("explicit-variable", explicit(expected, false)),
            ("explicit-fixed", explicit(expected, true)),
        ];
        if index < cases.len() {
            strategies.push(("li-signed", vec![format!("li t0, {}", expected as i64)]));
        }
        for (i, (strategy, lines)) in strategies.into_iter().enumerate() {
            let source = lines.join("\n");
            let assembled = assemble(&source).unwrap_or_else(|err| panic!("{source}: {err:?}"));
            assert_eq!(assembled.len() % 4, 0);
            let words: Vec<_> = assembled
                .bytes()
                .chunks_exact(4)
                .map(|word| u32::from_le_bytes(word.try_into().unwrap()))
                .collect();
            let (decoded, steps) = evaluate(&words);
            let observed = runtime(assembled.into_bytes(), &words, &mut emulator);
            assert_eq!(decoded, observed, "{source}");
            if i < 3 {
                failures[i] += usize::from(expected != observed);
                let (min, max, sum) = &mut width[i];
                *min = (*min).min(words.len());
                *max = (*max).max(words.len());
                *sum += words.len();
            }
            println!(
                "{index}\t{strategy}\t{expected:016x}\t{}\t{}\t{}\t{decoded:016x}\t{observed:016x}\t{}",
                lines.join("; "),
                words
                    .iter()
                    .map(|word| format!("{word:08x}"))
                    .collect::<Vec<_>>()
                    .join(" "),
                steps.join("; "),
                words.len()
            );
        }
    }
    assert!(failures[0] > 0);
    assert_eq!(failures[1..], [0, 0]);
    eprintln!("mismatches {failures:?}; (min,max,sum) {width:?}");
}

pub fn literal() {
    let constants = [
        0x7fff_f800u64,
        0xaaaa_aaaa_aaaa_aaaa,
        0x8000_0000_0000_0000,
        u64::MAX,
    ];
    let source = format!(
        "auipc t1, 0\nld t0, 24(t1)\nld t0, 32(t1)\nld t0, 40(t1)\nld t0, 48(t1)\njal zero, done\npool:\n.quad {:#x}, {:#x}, {:#x}, {:#x}\ndone:",
        constants[0], constants[1], constants[2], constants[3]
    );
    println!("source:\n{source}");
    let image = assemble(&source).unwrap();
    assert_eq!(image.label_address("pool"), Some(BASE + 24));
    assert_eq!(image.label_address("done"), Some(BASE + 56));
    let hex: Vec<_> = image
        .bytes()
        .chunks_exact(4)
        .map(|word| format!("{:08x}", u32::from_le_bytes(word.try_into().unwrap())))
        .collect();
    println!(
        "first six instruction words followed by eight data words:\n{}",
        hex.join(" ")
    );
    assert_eq!(&image.bytes()[..4], &0x0000_0317u32.to_le_bytes()); // t1 <- PC
    let mut emulator = Emulator::new();
    emulator.initialize_dram(image.bytes().to_vec());
    emulator.initialize_pc(BASE);
    emulator.cpu.execute().unwrap();
    assert_eq!(emulator.cpu.xregs.read(6), BASE);
    for (i, expected) in constants.into_iter().enumerate() {
        let at = 4 + 4 * i;
        let word = u32::from_le_bytes(image.bytes()[at..at + 4].try_into().unwrap());
        assert_eq!(word & 0x000f_ffff, 0x0003_3283); // ld x5, imm(x6)
        let disp = (word as i32) >> 20;
        assert_eq!(disp, 24 + i as i32 * 8);
        let literal = &image.bytes()[disp as usize..disp as usize + 8];
        let decoded = u64::from_le_bytes(literal.try_into().unwrap());
        emulator.cpu.execute().unwrap();
        let actual = emulator.cpu.xregs.read(5);
        println!(
            "LD x5, {disp}(x6): intended={expected:016x} decoded_LE={decoded:016x} rvemu={actual:016x}"
        );
        assert_eq!(decoded, expected);
        assert_eq!(actual, expected);
    }
    assert_eq!(&image.bytes()[20..24], &0x0240_006fu32.to_le_bytes()); // JAL zero, +36
    emulator.cpu.execute().unwrap();
    assert_eq!(emulator.cpu.pc, BASE + 56);
    println!("six executed words, 24 executable bytes, 32 pool bytes; jump skipped the pool");
    let relocation = "base: auipc t1, %pcrel_hi(pool)\nld t0, %pcrel_lo(base)(t1)\npool: .quad 1";
    println!("symbolic relocation syntax probe:\n{relocation}");
    match assemble(relocation) {
        Ok(image) => println!("assembled {} bytes", image.len()),
        Err(error) => println!("{error:?}"),
    }
}
