use ferreth_compiler::{
    orchestrator::execute_guest_evm_bytecode_with_initial_stack,
    rv64::{guest::GuestExecutionStatus, memory::EVM_STACK_REGION},
};
use revm::{interpreter::InstructionResult, primitives::U256};

#[path = "support/revm_frame.rs"]
mod revm_frame;

const LIMBS: [u64; 4] = [
    0x0123_4567_89ab_cdef,
    0xfedc_ba98_7654_3210,
    0x8000_0000_0000_0001,
    0xab00_7f80_605a_5001,
];

fn push(value: U256) -> Vec<u8> {
    [0x7f]
        .into_iter()
        .chain(value.to_be_bytes::<32>())
        .collect()
}

fn assert_frame(code: &[u8], seed: &[U256], limit: u64, exception: u64, gas: u64, stack: &[U256]) {
    let id = format!("code={code:02x?} depth={} gas={limit}", seed.len());
    let (interpreter, raw) = revm_frame::run_cancun_frame(&id, code, seed, limit).unwrap();
    let reference_status = match exception {
        0 => InstructionResult::Stop,
        1 => InstructionResult::StackOverflow,
        2 => InstructionResult::StackUnderflow,
        3 => InstructionResult::OutOfGas,
        _ => unreachable!(),
    };
    assert_eq!(raw.result, reference_status, "{id}");
    assert_eq!(raw.gas.limit(), limit, "{id}");
    let reference_remaining = if exception == 0 {
        assert_eq!(interpreter.stack.data().as_slice(), stack, "{id}");
        raw.gas.remaining()
    } else {
        // Exceptional frame settlement consumes the raw interpreter remainder.
        0
    };
    assert_eq!(reference_remaining, gas, "{id}");

    let execution = execute_guest_evm_bytecode_with_initial_stack(code, seed, limit)
        .unwrap_or_else(|error| panic!("{id}: {error:?}"));
    let guest = execution.guest_result();
    let status = if exception == 0 {
        GuestExecutionStatus::Normal
    } else {
        GuestExecutionStatus::GuestException
    };
    assert_eq!(
        (guest.status(), guest.exception_code()),
        (status, exception),
        "{id}"
    );
    assert_eq!(
        (guest.gas_limit(), guest.remaining_gas(), guest.gas_used()),
        (limit, gas, limit - gas),
        "{id}"
    );
    assert_eq!(guest.stack(), stack, "{id}");
    assert_eq!(
        guest.final_s1(),
        EVM_STACK_REGION.start() + 32 * stack.len() as u64,
        "{id}"
    );
}

#[test]
fn push0_pushes_zero_and_preserves_adjacent_instruction_boundaries() {
    assert_frame(&[0x5f], &[], 2, 0, 0, &[U256::ZERO]);
    assert_frame(&[0x50, 0x5f], &[U256::MAX], 4, 0, 0, &[U256::ZERO]);

    let mut code = push(U256::MAX);
    code.extend([0x5f, 0x60, 0x5f, 0x01, 0x5a, 0x00]);
    assert_frame(
        &code,
        &[],
        14,
        0,
        1,
        &[U256::MAX, U256::from(0x5f), U256::ONE],
    );
}

#[test]
fn push0_charges_two_before_checking_stack_capacity() {
    assert_frame(&[0x5f], &[], 0, 3, 0, &[]);
    assert_frame(&[0x5f], &[], 1, 3, 0, &[]);

    let full: Vec<_> = (1..=1024u64).map(U256::from).collect();
    let seed = &full[..1023];
    let mut filled = seed.to_vec();
    filled.push(U256::ZERO);
    assert_frame(&[0x5f], seed, 2, 0, 0, &filled);
    assert_frame(&[0x5f], &full, 1, 3, 0, &full);
    assert_frame(&[0x5f], &full, 2, 1, 0, &full);
    assert_frame(&[0x5f, 0x5f], seed, 3, 3, 0, &filled);
    assert_frame(&[0x5f, 0x5f], seed, 4, 1, 0, &filled);
}

#[test]
fn intermediate_push_widths_compose_across_limb_boundaries() {
    let immediate = U256::from_limbs(LIMBS).to_be_bytes::<32>();
    let mut code = push(U256::MAX);
    let mut stack = vec![U256::MAX];
    for width in 2..=31 {
        let bytes = &immediate[32 - width..];
        code.push(0x5f + width as u8);
        code.extend_from_slice(bytes);
        stack.push(U256::from_be_slice(bytes));
    }
    code.extend([0x60, 0x80, 0x5a, 0x00]);
    stack.extend([U256::from(0x80), U256::from(4)]);
    assert_frame(&code, &[], 102, 0, 4, &stack);
}

#[test]
fn intermediate_push_truncations_right_pad_at_eof() {
    let immediate = U256::from_limbs(LIMBS).to_be_bytes::<32>();
    for width in 2..=31 {
        let start = 32 - width;
        for supplied in [0, width - 1] {
            let bytes = &immediate[start..start + supplied];
            let mut code = vec![0x5f + width as u8];
            code.extend_from_slice(bytes);
            let mut padded = [0; 32];
            padded[start..start + supplied].copy_from_slice(bytes);
            assert_frame(&code, &[], 3, 0, 0, &[U256::from_be_bytes(padded)]);
        }
    }
}

#[test]
fn intermediate_push_charges_before_checking_stack_capacity() {
    let full: Vec<_> = (1..=1024u64).map(U256::from).collect();
    for width in 2..=31 {
        let mut code = vec![0xff; 1 + width];
        code[0] = 0x5f + width as u8;
        let mut pushed = full.clone();
        pushed[1023] = U256::from_be_slice(&code[1..]);
        assert_frame(&code, &full[..1023], 3, 0, 0, &pushed);
        assert_frame(&code, &full, 4, 1, 0, &full);
        assert_frame(&code, &full, 2, 3, 0, &full);
    }
}

#[test]
fn all_push32_truncations_right_pad_at_eof() {
    let code = push(U256::from_limbs(LIMBS));
    for supplied in 0..32 {
        let mut padded = [0; 32];
        padded[..supplied].copy_from_slice(&code[1..1 + supplied]);
        assert_frame(
            &code[..1 + supplied],
            &[],
            3,
            0,
            0,
            &[U256::from_be_bytes(padded)],
        );
    }
}

#[test]
fn push32_materializes_rf033_constants_in_every_limb() {
    for edge in [
        0x7fff_f7ff,
        0x7fff_f800,
        0x7fff_f801,
        0x7fff_ffff,
        0x8000_0000,
        0x0000_7fff_f801_0001,
    ] {
        for index in 0..4 {
            let mut limbs = LIMBS;
            limbs[index] = edge;
            let value = U256::from_limbs(limbs);
            assert_frame(&push(value), &[], 3, 0, 0, &[value]);
        }
    }
}

#[test]
fn push32_frames_cover_gas_and_capacity_boundaries() {
    let value = U256::from_limbs(LIMBS);
    let code = push(value);
    let full: Vec<_> = (1..=1024u64).map(U256::from).collect();
    for depth in [0, 1023, 1024] {
        let seed = &full[..depth];
        let mut pushed = seed.to_vec();
        pushed.push(value);
        for budget in [0, 1, 2, 3, 4, 1 << 63, u64::MAX] {
            let (exception, remaining, stack) = if budget < 3 {
                (3, 0, seed)
            } else if depth == 1024 {
                (1, 0, seed)
            } else {
                (0, budget - 3, pushed.as_slice())
            };
            assert_frame(&code, seed, budget, exception, remaining, stack);
        }
    }

    let mut repeated = code.clone();
    repeated.extend(push(U256::MAX));
    let mut after_first = full[..1023].to_vec();
    after_first.push(value);
    for (budget, exception) in [(5, 3), (6, 1), (10, 1)] {
        assert_frame(&repeated, &full[..1023], budget, exception, 0, &after_first);
    }

    let mut underflow = code;
    underflow.extend([0x01, 0x00]);
    assert_frame(&underflow, &[], 6, 2, 0, &[value]);
}

#[test]
fn push32_composes_with_stop_eof_and_mixed_successors() {
    let value = U256::from_limbs(LIMBS);
    let mut stopped = push(value);
    stopped.extend([0, 0xff]);
    assert_frame(&stopped, &[], 3, 0, 0, &[value]);
    for dead in [&stopped[..1], &stopped[..33]] {
        let code: Vec<_> = [0].into_iter().chain(dead.iter().copied()).collect();
        assert_frame(&code, &[], 0, 0, 0, &[]);
    }

    for (prefix, seed, used, stack) in [
        (&[0x60, 1][..], &[][..], 3, vec![U256::ONE, value]),
        (&[0x50][..], &[U256::ONE][..], 2, vec![value]),
        (
            &[0x80][..],
            &[U256::ONE][..],
            3,
            vec![U256::ONE, U256::ONE, value],
        ),
        (
            &[0x01][..],
            &[U256::ONE, U256::ONE][..],
            3,
            vec![U256::from(2), value],
        ),
        (
            &[0x03][..],
            &[U256::ONE, U256::ONE][..],
            3,
            vec![U256::ZERO, value],
        ),
    ] {
        let code: Vec<_> = prefix.iter().copied().chain(push(value)).collect();
        assert_frame(&code, seed, used + 3, 0, 0, &stack);
    }

    let mut gas = vec![0x5a];
    gas.extend(push(value));
    gas.push(0x5a);
    assert_frame(&gas, &[], 10, 0, 3, &[U256::from(8), value, U256::from(3)]);

    let mut mixed = push(value);
    mixed.extend([0x80, 0x60, 1, 0x01, 0x03, 0x5a, 0x50, 0x50]);
    assert_frame(&mixed, &[], 16, 3, 0, &[U256::ONE]);
    assert_frame(&mixed, &[], 21, 0, 0, &[]);
    mixed.push(0);
    assert_frame(&mixed, &[], 21, 0, 0, &[]);

    let mut adjacent = push(U256::ZERO);
    adjacent.extend(push(U256::MAX));
    assert_frame(&adjacent, &[], 6, 0, 0, &[U256::ZERO, U256::MAX]);

    for (lower, upper) in (1..=3)
        .map(|limb| U256::ONE << (limb * 64))
        .chain([U256::ZERO])
        .map(|boundary| (boundary.wrapping_sub(U256::ONE), boundary))
    {
        let mut carry = push(lower);
        carry.extend([0x60, 1, 0x01]);
        assert_frame(&carry, &[], 9, 0, 0, &[upper]);

        let mut borrow = vec![0x60, 1];
        borrow.extend(push(upper));
        borrow.push(0x03);
        assert_frame(&borrow, &[], 9, 0, 0, &[lower]);
    }
}
