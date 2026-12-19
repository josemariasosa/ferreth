//! Public-API baseline witness for the compiler housekeeping checkpoints.
//! Compiled as a standalone client by capture.py against the selected revision.

use std::{fs, path::Path};

use alloy_primitives::U256;
use ferreth_compiler::{
    compiler::{compile_evm_bytecode, CompiledRv64Program},
    decode_detailed,
    disassembler::parse_hex,
    orchestrator::{self, OrchestratorError, OrchestratorResult},
    rv64::{
        executor::{IntegerRegister, Rv64Executor, RvemuExecutor},
        guest::{initialize_guest_state, read_evm_word, write_evm_word},
        memory::{EVM_STACK_REGION, METADATA_REGION, UNASSIGNED_REGION},
    },
    Opcode,
};

fn image(path: &Path, program: &CompiledRv64Program) {
    fs::write(path.join("assembly.s"), program.assembly()).unwrap();
    fs::write(path.join("image.bin"), program.machine_code()).unwrap();
    fs::write(
        path.join("layout.txt"),
        format!(
            "entry={} exit={} limit={} normal={} exceptional={} publishers={:?}\n",
            program.entry_pc(),
            program.exit_pc(),
            program.instruction_limit(),
            program.normal_termination_instructions(),
            program.exceptional_termination_instructions(),
            program.termination_entry_pcs()
        ),
    )
    .unwrap();
}

fn result(path: &Path, outcome: Result<OrchestratorResult, OrchestratorError>) {
    let record = match outcome {
        Ok(observed) => {
            fs::write(path.join("executed.s"), observed.assembly()).unwrap();
            fs::write(path.join("executed.bin"), observed.machine_code()).unwrap();
            format!(
                "{:?}\n{:?}\nexecutor={:?}\n",
                observed.guest_result(),
                observed.instruction_metrics(),
                observed.executor_identity()
            )
        }
        Err(error) => format!("{error:?}\n{error}\n"),
    };
    fs::write(path.join("result.txt"), record).unwrap();
}

// Record observed publisher selection, both execution reports and actual
// memory/metadata, including resource and exceptional routes. Only bounded
// active extents are selected for this observation.
fn step(path: &Path, program: &CompiledRv64Program, stack: &[U256], gas: u64) {
    let mut executor = RvemuExecutor::new().unwrap();
    executor.load_code(program.machine_code()).unwrap();
    executor
        .write_memory(program.exit_pc(), &0x0010_0073u32.to_le_bytes())
        .unwrap();
    initialize_guest_state(&mut executor, gas).unwrap();
    for (index, word) in stack.iter().enumerate() {
        write_evm_word(&mut executor, index, *word).unwrap();
    }
    executor.write_register(
        IntegerRegister::EVM_STACK_NEXT_FREE,
        EVM_STACK_REGION.start() + stack.len() as u64 * 32,
    );
    let body = executor
        .execute_until(
            program.entry_pc(),
            program.termination_entry_pcs(),
            program.instruction_limit(),
        )
        .unwrap();
    let body_state = state(&mut executor);
    let publisher = executor
        .execute(
            body.exit_pc,
            program.exit_pc(),
            program.instruction_limit() - body.executed_instructions,
        )
        .unwrap();
    let publication = state(&mut executor);
    fs::write(
        path.join("steps.txt"),
        format!("{body:?}\n{body_state}\n{publisher:?}\n{publication}\n"),
    )
    .unwrap();
}

fn state(executor: &mut RvemuExecutor) -> String {
    let mut metadata = [0; 88];
    executor
        .read_memory(METADATA_REGION.start(), &mut metadata)
        .unwrap();
    let s0 = executor.read_register(IntegerRegister::EVM_STACK_BASE);
    let s1 = executor.read_register(IntegerRegister::EVM_STACK_NEXT_FREE);
    let depth = (s1 - s0) / 32;
    assert!(depth <= 1024);
    let stack = (0..depth as usize)
        .map(|i| read_evm_word(executor, i).unwrap())
        .collect::<Vec<_>>();
    let active = u64::from_le_bytes(metadata[0x38..0x40].try_into().unwrap());
    assert!(active <= 128);
    let mut memory = vec![0; (active * 32) as usize];
    executor
        .read_memory(EVM_STACK_REGION.end(), &mut memory)
        .unwrap();
    format!("s0={s0:#x} s1={s1:#x} metadata={metadata:?} stack={stack:?} memory={memory:?}")
}

fn frame(root: &Path, id: &str, code: &[u8], stack: &[U256], gas: u64, stepped: bool) {
    let path = root.join(id);
    fs::create_dir(&path).unwrap();
    fs::write(path.join("input.bin"), code).unwrap();
    fs::write(
        path.join("input.txt"),
        format!("gas={gas} stack={stack:?}\n"),
    )
    .unwrap();
    fs::write(
        path.join("decode.txt"),
        format!("{:?}\n", decode_detailed(code)),
    )
    .unwrap();
    match compile_evm_bytecode(code) {
        Ok(program) => {
            image(&path, &program);
            if stepped {
                step(&path, &program, stack, gas);
            }
        }
        Err(error) => fs::write(
            path.join("compile-error.txt"),
            format!("{error:?}\n{error}\n"),
        )
        .unwrap(),
    }
    result(
        &path,
        orchestrator::execute_guest_evm_bytecode_with_initial_stack(code, stack, gas),
    );
    if path.join("executed.bin").exists() {
        assert_eq!(
            fs::read(path.join("image.bin")).unwrap(),
            fs::read(path.join("executed.bin")).unwrap()
        );
        assert_eq!(
            fs::read(path.join("assembly.s")).unwrap(),
            fs::read(path.join("executed.s")).unwrap()
        );
    }
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let root = Path::new(&args[1]);
    fs::create_dir(root).unwrap();
    let full = (1..=1024).map(U256::from).collect::<Vec<_>>();
    let values = (1..=17).map(U256::from).collect::<Vec<_>>();
    let patterned = U256::from_be_bytes(std::array::from_fn::<_, 32, _>(|i| i as u8 + 1));
    let wide = [patterned, U256::from(65)];

    for (id, code, gas) in [
        ("eof", &[][..], 0),
        ("stop-dead", &[0, 0x02][..], 0),
        ("gas", &[0x5a][..], 2),
        ("gas-short", &[0x5a][..], 1),
        ("gas-max", &[0x5a][..], u64::MAX),
        ("unsupported", &[0x60, 0, 0x02][..], 3),
    ] {
        frame(root, id, code, &[], gas, false);
    }
    for width in 0..=32u8 {
        let mut code = vec![0x5f + width];
        code.extend(1..=width);
        let cost = if width == 0 { 2 } else { 3 };
        frame(root, &format!("push-{width:02}"), &code, &[], cost, false);
        if width != 0 {
            code.pop();
            frame(
                root,
                &format!("push-{width:02}-truncated"),
                &code,
                &[],
                cost,
                false,
            );
        }
    }
    for depth in 1..=16u8 {
        for (name, opcode, needed) in [
            ("dup", 0x7f + depth, depth as usize),
            ("swap", 0x8f + depth, depth as usize + 1),
        ] {
            frame(
                root,
                &format!("{name}-{depth:02}"),
                &[opcode],
                &values[..needed],
                3,
                false,
            );
            frame(
                root,
                &format!("{name}-{depth:02}-underflow"),
                &[opcode],
                &values[..needed - 1],
                3,
                false,
            );
        }
    }
    for opcode in [
        0x01, 0x03, 0x10, 0x11, 0x12, 0x14, 0x15, 0x16, 0x17, 0x19, 0x1b, 0x1c, 0x50,
    ] {
        let stack = if matches!(opcode, 0x15 | 0x19 | 0x50) {
            &wide[..1]
        } else {
            &wide[..]
        };
        let cost = if opcode == 0x50 { 2 } else { 3 };
        for (suffix, seed, gas) in [
            ("exact", stack, cost),
            ("short", stack, cost - 1),
            ("underflow", &stack[..stack.len() - 1], cost),
        ] {
            frame(
                root,
                &format!("op-{opcode:02x}-{suffix}"),
                &[opcode],
                seed,
                gas,
                false,
            );
        }
    }
    for (id, code, cost) in [
        ("push-full", &[0x60, 5][..], 3),
        ("dup16-full", &[0x8f][..], 3),
        ("gas-full", &[0x5a][..], 2),
    ] {
        frame(root, id, code, &full, cost, false);
        frame(root, &format!("{id}-short"), code, &full, cost - 1, false);
    }
    let too_deep = vec![U256::ZERO; 1025];
    frame(root, "too-deep", &[0], &too_deep, 0, false);
    for offset in [0u64, 1, 31, 32, 33] {
        let code = [0x52, 0x51];
        let stack = [U256::from(offset), patterned, U256::from(offset)];
        let cost = 6 + (offset + 63) / 32 * 3;
        frame(
            root,
            &format!("memory-{offset}-exact"),
            &code,
            &stack,
            cost,
            true,
        );
        frame(
            root,
            &format!("memory-{offset}-short"),
            &code,
            &stack,
            cost - 1,
            true,
        );
    }
    for (id, code, stack, gas) in [
        ("mload-wide", vec![0x51], vec![U256::MAX], u64::MAX),
        (
            "mstore-wide",
            vec![0x52],
            vec![patterned, U256::MAX],
            u64::MAX,
        ),
        (
            "mload-capacity",
            vec![0x51],
            vec![U256::from(UNASSIGNED_REGION.size())],
            u64::MAX,
        ),
        ("mload-zero", vec![0x51], vec![U256::ZERO], 6),
        (
            "return-empty",
            vec![0xf3, 0x02],
            vec![U256::ZERO, U256::MAX],
            0,
        ),
        (
            "return-range",
            parse_hex("602a5f5260205ff3").unwrap(),
            vec![],
            16,
        ),
        (
            "return-short",
            parse_hex("602a5f5260205ff3").unwrap(),
            vec![],
            15,
        ),
        (
            "mload-composition",
            parse_hex("602a5f5260015100").unwrap(),
            vec![],
            20,
        ),
        (
            "mload-composition-short",
            parse_hex("602a5f5260015100").unwrap(),
            vec![],
            19,
        ),
    ] {
        frame(root, id, &code, &stack, gas, true);
    }
    let prefix = "60076007600290018060010310151980176001166001146002115f127f0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f201760411b60011c819060015250";
    for (id, suffix, gas) in [
        ("word-combined", "5a60415ff3", 110),
        ("word-combined-short", "5a60415ff3", 109),
        ("word-end", "5a", 102),
        ("word-underflow", "1b", 103),
    ] {
        let code = parse_hex(&format!("{prefix}{suffix}")).unwrap();
        frame(root, id, &code, &[], gas, true);
    }
    let mut reserve = vec![0x1b, 0x8f, 0x8f, 0x9f, 0x1c];
    reserve.extend([0x10, 0x11, 0x12, 0x14, 0x15, 0x16, 0x17, 0x19]);
    reserve.extend([0x19; 4]);
    reserve.extend([0x14; 7469]);
    frame(root, "reservation", &reserve, &[], 2, false);
    reserve.push(0);
    frame(root, "reservation-excess", &reserve, &[], 2, false);

    for (id, outcome) in [
        ("isolated-push1", orchestrator::execute_guest_push1(5)),
        (
            "isolated-add",
            orchestrator::execute_guest_add(patterned, U256::ONE),
        ),
        (
            "isolated-sub",
            orchestrator::execute_guest_sub(patterned, U256::ONE),
        ),
        ("isolated-pop", orchestrator::execute_guest_pop()),
        ("isolated-dup", orchestrator::execute_guest_dup1()),
        (
            "isolated-add-underflow",
            orchestrator::execute_guest_add_with_initial_stack(&[]),
        ),
        (
            "isolated-sub-underflow",
            orchestrator::execute_guest_sub_with_initial_stack(&[patterned]),
        ),
        (
            "isolated-pop-underflow",
            orchestrator::execute_guest_pop_with_initial_stack(&[]),
        ),
        (
            "isolated-dup-underflow",
            orchestrator::execute_guest_dup1_with_initial_stack(&[]),
        ),
    ] {
        let path = root.join(id);
        fs::create_dir(&path).unwrap();
        result(&path, outcome);
    }
    for opcode in [Opcode::Add, Opcode::Sub] {
        fs::write(
            root.join(format!("standalone-{}.s", opcode.name())),
            opcode.assembly(),
        )
        .unwrap();
    }
}
