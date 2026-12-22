// Copyright 2026 The bitvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub(crate) type B = bitvec::BitVec;

pub(crate) fn new() -> B {
    B::new()
}

pub(crate) fn bit(a: &B, i: usize) -> bool {
    a.get(i) == Some(true)
}

pub(crate) fn and(a: &mut B, b: &B) {
    a.bitand_assign(b);
}

fn main() {
    times::all();
}
