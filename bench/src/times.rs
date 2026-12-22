// Copyright 2026 The bitvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `bitvec`, with which it compares: see README.md. The type
// `B` and the functions `new`, `bit` and `and` stand for each crate's own.

use crate::{and, bit, new};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 15;
const ROUNDS: usize = 200;
const BITS: usize = 4096;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<28} {:>9}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn pattern(seed: u64) -> Vec<bool> {
    let mut state = seed;
    let mut out = Vec::new();
    for _ in 0..BITS {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push(state >> 63 == 1);
    }
    out
}

pub fn all() {
    let bits = pattern(20261223);
    let other_bits = pattern(7);
    let (mut best_push, mut best_get, mut best_count, mut best_find, mut best_and) =
        (u64::MAX, u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    let mut a = new();
    let mut b = new();
    let mut late = new();
    for i in 0..BITS {
        a.push(bits[i]);
        b.push(other_bits[i]);
        late.push(i == BITS - 1);
    }
    for _ in 0..RUNS {
        // Push 4096 bits into a new vector.
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut v = new();
            for &bit in bits.iter() {
                v.push(bit);
            }
            black_box(&v);
        }
        best_push = best_push.min(start.elapsed().as_nanos() as u64);

        // Read each of 4096 bits.
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut ones = 0usize;
            let mut i = 0;
            while i < BITS {
                if bit(black_box(&a), i) {
                    ones += 1;
                }
                i += 1;
            }
            black_box(ones);
        }
        best_get = best_get.min(start.elapsed().as_nanos() as u64);

        // Count the ones of 4096 bits.
        let start = Instant::now();
        for _ in 0..ROUNDS {
            black_box(black_box(&a).count_ones());
        }
        best_count = best_count.min(start.elapsed().as_nanos() as u64);

        // Find the one 1 among 4096 bits, at the end.
        let start = Instant::now();
        for _ in 0..ROUNDS {
            black_box(black_box(&late).first_one());
        }
        best_find = best_find.min(start.elapsed().as_nanos() as u64);

        // `&=` of two vectors of 4096 bits.
        let start = Instant::now();
        for _ in 0..ROUNDS {
            and(black_box(&mut a), &b);
        }
        best_and = best_and.min(start.elapsed().as_nanos() as u64);
    }
    report("push, per bit", best_push, ROUNDS * BITS);
    report("get, per bit", best_get, ROUNDS * BITS);
    report("count_ones of 4096 bits", best_count, ROUNDS);
    report("first_one of 4096 bits", best_find, ROUNDS);
    report("&= of 4096 bits", best_and, ROUNDS);
}
