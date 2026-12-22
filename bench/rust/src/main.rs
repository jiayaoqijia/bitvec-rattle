// Copyright 2026 The bitvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use bitvec::prelude::*;

pub(crate) type B = BitVec<usize, Lsb0>;

pub(crate) fn new() -> B {
    B::new()
}

pub(crate) fn bit(a: &B, i: usize) -> bool {
    a.get(i).map(|b| *b) == Some(true)
}

pub(crate) fn and(a: &mut B, b: &B) {
    *a.as_mut_bitslice() &= b.as_bitslice();
}

fn main() {
    times::all();
}
