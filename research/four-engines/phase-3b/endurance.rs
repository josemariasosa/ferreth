use std::{
    error::Error,
    fs,
    hint::black_box,
    io::{self, Write},
    panic::catch_unwind,
    path::Path,
    thread,
    time::{Duration, Instant},
};

use alloy_primitives::U256;
use ferreth_compiler::{
    compiler::compile_evm_bytecode, execution::random_u256,
    orchestrator::execute_guest_evm_bytecode_with_initial_stack, phase3b_observer,
    rv64::guest::GuestExecutionStatus,
};

struct Specimen {
    id: &'static str,
    code: Vec<u8>,
    initial: Vec<U256>,
    gas: u64,
    exception: u64,
    remaining: u64,
    expected: Vec<U256>,
}

fn empty() -> Specimen {
    Specimen {
        id: "empty",
        code: vec![],
        initial: vec![],
        gas: 0,
        exception: 0,
        remaining: 0,
        expected: vec![],
    }
}

fn specimens() -> Vec<Specimen> {
    let word = |value: u64| U256::from(value);
    let limb = U256::from_limbs([0, 1, 0, 0]);
    let low_max = word(u64::MAX);
    let high = U256::from_limbs([17, 0, 11, 7]);
    let mut seed = 42;
    let full: Vec<_> = (0..1024).map(|_| random_u256(&mut seed)).collect();
    let push_repeat = |n| [0x60, 2].repeat(n);
    let mut push32 = vec![0x7f];
    push32.extend(high.to_be_bytes::<32>());
    push32.extend([0x80, 0x50, 0x00]);
    let mut specs = Vec::new();
    macro_rules! specimen {
        ($id:literal, $code:expr, $initial:expr, $gas:literal, $ex:literal, $left:literal, $expected:expr) => {
            specs.push(Specimen {
                id: $id,
                code: $code,
                initial: $initial,
                gas: $gas,
                exception: $ex,
                remaining: $left,
                expected: $expected,
            });
        };
    }

    // Short normal, long exceptional, repeated in order. Long images contain
    // 46 or 47 PUSH1/GAS fragments, following the frozen length-boundary cases.
    specimen!("stop-zero", vec![0], vec![], 0, 0, 0, vec![]);
    let mut pop_past_empty = push_repeat(46);
    pop_past_empty.extend([0x50; 47]);
    specimen!(
        "pop-prefix-underflow",
        pop_past_empty,
        vec![],
        233,
        2,
        0,
        vec![]
    );
    specimen!(
        "add-limb-carry",
        vec![1, 0],
        vec![low_max, U256::ONE],
        3,
        0,
        0,
        vec![limb]
    );
    specimen!(
        "push1-seeded-overflow",
        push_repeat(47),
        full.clone(),
        3,
        1,
        0,
        full.clone()
    );
    specimen!(
        "sub-limb-borrow",
        vec![3, 0],
        vec![U256::ONE, limb],
        6,
        0,
        3,
        vec![low_max]
    );
    specimen!(
        "push1-prefix-oog",
        push_repeat(47),
        vec![],
        6,
        3,
        0,
        vec![word(2); 2]
    );
    specimen!("push32-dup-pop-stop", push32, vec![], 8, 0, 0, vec![high]);
    specimen!(
        "gas-prefix-oog",
        vec![0x5a; 46],
        vec![],
        5,
        3,
        0,
        vec![word(3), word(1)]
    );
    specimen!(
        "gas-pair-stop",
        vec![0x5a, 0x5a, 0],
        vec![high],
        10,
        0,
        6,
        vec![high, word(8), word(6)]
    );
    let mut pop_then_overflow = vec![0x50];
    pop_then_overflow.extend(push_repeat(46));
    let mut replaced = full[..1023].to_vec();
    replaced.push(word(2));
    specimen!(
        "pop-push-prefix-overflow",
        pop_then_overflow,
        full,
        8,
        1,
        0,
        replaced
    );
    specimen!(
        "push32-truncated",
        vec![0x7f, 0x80],
        vec![],
        3,
        0,
        0,
        vec![U256::ONE << 255]
    );
    let mut add_then_oog = vec![1];
    add_then_oog.extend(push_repeat(46));
    specimen!(
        "add-prefix-oog",
        add_then_oog,
        vec![U256::MAX, U256::ONE],
        3,
        3,
        0,
        vec![U256::ZERO]
    );
    specimen!(
        "sub-wrap",
        vec![3],
        vec![U256::ONE, U256::ZERO],
        3,
        0,
        0,
        vec![U256::MAX]
    );
    let mut sub_then_underflow = vec![3, 1];
    sub_then_underflow.extend(push_repeat(46));
    specimen!(
        "sub-prefix-underflow",
        sub_then_underflow,
        vec![word(7), word(10)],
        6,
        2,
        0,
        vec![word(3)]
    );
    specimen!(
        "historical-mixed",
        vec![0x60, 3, 0x60, 7, 1, 0x60, 20, 0x60, 5, 3, 1],
        vec![],
        30,
        0,
        9,
        vec![U256::MAX - word(4)]
    );
    let mut zero_gas = vec![0x5a];
    zero_gas.extend(push_repeat(46));
    specimen!("zero-gas-priority", zero_gas, vec![], 0, 3, 0, vec![]);
    specs
}

struct Expected<'a> {
    spec: &'a Specimen,
    publisher: u64,
    registry: Option<(String, Vec<u8>)>,
}

fn prepare<'a>(spec: &'a Specimen, registry: &Path, record: bool) -> Expected<'a> {
    let program = compile_evm_bytecode(&spec.code).expect("compile expected publisher map");
    let roles = program
        .assembly()
        .lines()
        .filter_map(|line| match line {
            "normal_exit:" => Some(0),
            "push1_stack_overflow_exit:" => Some(1),
            "binary_stack_underflow_exit:" => Some(2),
            "out_of_gas_exit:" => Some(3),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(roles.len(), program.termination_entry_pcs().len());
    let index = roles
        .iter()
        .position(|&role| role == spec.exception)
        .unwrap();
    let publisher = program.termination_entry_pcs()[index];
    let observation = if record {
        None
    } else {
        Some((
            fs::read_to_string(registry.join(spec.id)).expect("read bounded registry observation"),
            fs::read(registry.join(format!("{}.bin", spec.id)))
                .expect("read bounded registry image"),
        ))
    };
    Expected {
        spec,
        publisher,
        registry: observation,
    }
}

#[repr(C)]
#[derive(Default)]
struct MallocStatistics {
    blocks_in_use: u32,
    size_in_use: usize,
    max_size_in_use: usize,
    size_allocated: usize,
}

unsafe extern "C" {
    fn malloc_zone_statistics(zone: *mut std::ffi::c_void, stats: *mut MallocStatistics);
}

fn checkpoint(stage: &str, count: usize) {
    let mut stats = MallocStatistics::default();
    // Darwin's malloc.h specifies that a null zone returns statistics for all zones.
    unsafe { malloc_zone_statistics(std::ptr::null_mut(), &mut stats) };
    println!(
        "checkpoint {stage} {count} {} {} {}",
        stats.blocks_in_use, stats.size_in_use, stats.size_allocated
    );
    io::stdout().flush().unwrap();
    let ack = format!("ack-{stage}-{count}");
    while !Path::new(&ack).exists() {
        thread::sleep(Duration::from_millis(10));
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 5, "A|B count registry-directory record|compare");
    let cases = match args[1].as_str() {
        "A" => vec![empty()],
        "B" => specimens(),
        _ => panic!("unknown campaign"),
    };
    let count: usize = args[2].parse()?;
    let registry = Path::new(&args[3]);
    let record = match args[4].as_str() {
        "record" => true,
        "compare" => false,
        _ => panic!("unknown reference mode"),
    };
    let entries = cases
        .iter()
        .map(|case| prepare(case, registry, record))
        .collect::<Vec<_>>();
    let mut output = io::BufWriter::new(fs::File::create("latency.tsv")?);
    writeln!(output, "id\tframe_ns\tconstruction_ns\texecution_ns")?;
    let mut completed = 0;
    checkpoint("baseline", 0);
    let start = Instant::now();
    for index in 0..count {
        let entry = &entries[index % entries.len()];
        let case = entry.spec;
        let attempt = index + 1;
        let frame_start = Instant::now();
        let result = match catch_unwind(|| {
            execute_guest_evm_bytecode_with_initial_stack(&case.code, &case.initial, case.gas)
        }) {
            Ok(Ok(result)) => result,
            Ok(Err(error)) => {
                return Err(format!(
                    "attempted={attempt} completed={index} {} host error {error:?}",
                    case.id
                )
                .into())
            }
            Err(_) => {
                return Err(format!(
                    "attempted={attempt} completed={index} {} caught panic",
                    case.id
                )
                .into())
            }
        };
        let total_ns = frame_start.elapsed().as_nanos();
        let observed = phase3b_observer::take();
        let guest = result.guest_result();
        let metrics = result.instruction_metrics();
        let expected_status = if case.exception == 0 {
            GuestExecutionStatus::Normal
        } else {
            GuestExecutionStatus::GuestException
        };
        let actual = (
            guest.status(),
            guest.exception_code(),
            guest.gas_limit(),
            guest.remaining_gas(),
            guest.gas_used(),
            observed.publisher,
        );
        let expected = (
            expected_status,
            case.exception,
            case.gas,
            case.remaining,
            case.gas - case.remaining,
            entry.publisher,
        );
        if actual != expected
            || guest.stack() != case.expected
            || metrics.total() != metrics.opcode_body() + metrics.guest_termination()
        {
            return Err(format!("attempted={attempt} completed={index} {} mismatch: {actual:?} != {expected:?}; stack {:?} != {:?}; {metrics:?}", case.id, guest.stack(), case.expected).into());
        }
        if args[1] == "A"
            && (
                metrics.opcode_body(),
                metrics.guest_termination(),
                metrics.total(),
            ) != (0, 9, 9)
        {
            return Err(
                format!("attempted={attempt} completed={index} empty counts: {metrics:?}").into(),
            );
        }
        let observation = format!(
            "{}\t{:?}\t{}\t{}\t{}\t0x{:08x}\t{}\t{}\t{}\t{}\n",
            case.id,
            guest.status(),
            guest.exception_code(),
            guest.remaining_gas(),
            guest.gas_used(),
            observed.publisher,
            metrics.opcode_body(),
            metrics.guest_termination(),
            metrics.total(),
            result.machine_code().len()
        );
        match &entry.registry {
            Some((expected, _)) if &observation != expected => {
                return Err(format!("attempted={attempt} completed={index} registry mismatch {observation:?} != {expected:?}").into());
            }
            Some((_, image)) if result.machine_code() != image => {
                return Err(format!(
                    "attempted={attempt} completed={index} {} RV64 image bytes differ",
                    case.id
                )
                .into());
            }
            None if index < entries.len() => {
                fs::write(registry.join(case.id), &observation)?;
                fs::write(
                    registry.join(format!("{}.bin", case.id)),
                    result.machine_code(),
                )?;
            }
            _ => {}
        }
        black_box(&result);
        writeln!(
            output,
            "{}\t{total_ns}\t{}\t{}",
            case.id,
            observed.construction.as_nanos(),
            observed.execution.as_nanos()
        )?;
        completed += 1;
        drop(result);
        if attempt == count
            || (count >= 5000 && attempt % 250 == 0)
            || (count < 5000 && attempt % 16 == 0)
        {
            checkpoint("drop", attempt);
        }
    }
    println!("summary attempted={count} completed={} mismatches=0 caught_panics=0 host_errors=0 loop_elapsed_ns={}",
        completed, start.elapsed().as_nanos());
    output.flush()?;
    thread::sleep(Duration::from_secs(5));
    checkpoint("settled", count);
    if count == 5000 {
        thread::sleep(Duration::from_secs(10));
        checkpoint("extended", count);
    }
    println!("done");
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    run()
}
