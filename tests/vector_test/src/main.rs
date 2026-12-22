// Copyright 2026 The bitvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use bitvec::{view_bits, view_bits_mut, BitOrder, BitSlice, BitStore, BitVec, Lsb0, Msb0};

fn mix(digest: u64, x: u64) -> u64 {
    (digest ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23)
}

fn opt(v: Option<usize>) -> u64 {
    match v {
        Some(x) => x as u64 + 1,
        None => 0,
    }
}

fn bit(v: Option<bool>) -> u64 {
    match v {
        Some(true) => 2,
        Some(false) => 1,
        None => 0,
    }
}

fn digest(bits: &BitVec) -> std::vec::Vec<u64> {
    let mut d = 0;
    let mut i = 0;
    while i < bits.len() {
        d = mix(d, (bits.get(i) == Some(true)) as u64);
        i += 1;
    }
    vec![bits.len() as u64, d]
}

fn slice_digest<T: BitStore, O: BitOrder>(bits: &BitSlice<'_, T, O>) -> std::vec::Vec<u64> {
    let mut d = 0;
    let mut i = 0;
    while i < bits.len() {
        d = mix(d, (bits.get(i) == Some(true)) as u64);
        i += 1;
    }
    vec![bits.len() as u64, d]
}

struct State {
    a: BitVec,
    b: BitVec,
    // The memory: its words, their type and order, and the source bytes.
    raw: std::vec::Vec<u64>,
    t: u64,
    o: u64,
    src: std::vec::Vec<u8>,
}

// An operation `op` on the bits of `words` in the order `O`, from bit x[0] to before x[1].
fn on_words<T: BitStore, O: BitOrder>(words: &mut [T], src: &[u8], op: u8, x: &[u64]) -> std::vec::Vec<u64> {
    let (f, t) = (x[0] as usize, x[1] as usize);
    match op {
        b'z' | b'l' => slice_digest(&view_bits::<T, O>(words)),
        b'v' => {
            let all = view_bits::<T, O>(words);
            let bits = all.slice(f, t);
            let d = slice_digest(&bits);
            let n = bits.len();
            let fits = 1 <= n && n <= 64;
            let (le, be) = if fits { (bits.load_le(), bits.load_be()) } else { (0, 0) };
            let (left, right) = bits.split_at(x[2] as usize);
            let dl = slice_digest(&left);
            let dr = slice_digest(&right);
            vec![
                n as u64,
                d[0],
                d[1],
                bits.count_ones() as u64,
                bit(bits.first()),
                bit(bits.last()),
                bit(bits.get(x[3] as usize)),
                fits as u64,
                le,
                be,
                dl[0],
                dl[1],
                dr[0],
                dr[1],
            ]
        }
        b'e' => {
            let source = view_bits::<u8, Lsb0>(src);
            let other = source.slice(x[2] as usize, (x[2] + x[3]) as usize);
            vec![view_bits::<T, O>(words).slice(f, t).eq(&other) as u64]
        }
        _ => {
            {
                let mut bits = view_bits_mut::<T, O>(words).slice(f, t);
                match op {
                    b'S' => bits.set(x[2] as usize, x[3] == 1),
                    b'F' => bits.fill(x[2] == 1),
                    b'C' => {
                        let source = view_bits::<u8, Lsb0>(src);
                        bits.copy_from_bitslice(&source.slice(x[2] as usize, x[2] as usize + (t - f)));
                    }
                    b'L' => bits.store_le(x[2]),
                    _ => bits.store_be(x[2]),
                }
            }
            slice_digest(&view_bits::<T, O>(words))
        }
    }
}

// Runs `on_words` on the memory, with its words as their type.
macro_rules! typed {
    ($st:expr, $ty:ty, $op:expr, $x:expr) => {{
        let mut words: std::vec::Vec<$ty> = std::vec::Vec::new();
        let mut k = 0;
        while k < $st.raw.len() {
            words.push($st.raw[k] as $ty);
            k += 1;
        }
        let result = if $st.o == 0 {
            on_words::<$ty, Lsb0>(&mut words, &$st.src, $op, $x)
        } else {
            on_words::<$ty, Msb0>(&mut words, &$st.src, $op, $x)
        };
        let mut k = 0;
        while k < words.len() {
            $st.raw[k] = words[k] as u64;
            k += 1;
        }
        result
    }};
}

fn memory(st: &mut State, op: u8, x: &[u64]) -> std::vec::Vec<u64> {
    let none = [0u64, 0, 0, 0];
    let x = if x.is_empty() { &none[..] } else { x };
    match st.t {
        0 => typed!(st, u8, op, x),
        1 => typed!(st, u16, op, x),
        2 => typed!(st, u32, op, x),
        _ => typed!(st, u64, op, x),
    }
}

fn answer(st: &mut State, op: &[u8], x: &[u64]) -> std::vec::Vec<u64> {
    match (op[0], op[1]) {
        (b'a', b'z') => {
            st.a = BitVec::new();
            st.b = BitVec::new();
            vec![]
        }
        (b'a', b'p') => {
            st.a.push(x[0] == 1);
            vec![]
        }
        (b'a', b'o') => vec![bit(st.a.pop())],
        (b'a', b'i') => {
            st.a.insert(x[0] as usize, x[1] == 1);
            vec![]
        }
        (b'a', b'r') => vec![st.a.remove(x[0] as usize) as u64],
        (b'a', b's') => {
            st.a.set(x[0] as usize, x[1] == 1);
            vec![]
        }
        (b'a', b'R') => vec![st.a.replace(x[0] as usize, x[1] == 1) as u64],
        (b'a', b'w') => {
            st.a.swap(x[0] as usize, x[1] as usize);
            vec![]
        }
        (b'a', b'g') => vec![bit(st.a.get(x[0] as usize))],
        (b'a', b't') => {
            st.a.truncate(x[0] as usize);
            vec![]
        }
        (b'a', b'e') => {
            st.a.resize(x[0] as usize, x[1] == 1);
            vec![]
        }
        (b'a', b'f') => {
            st.a.fill(x[0] == 1);
            vec![]
        }
        (b'a', b'n') => {
            let a = std::mem::replace(&mut st.a, BitVec::new());
            st.a = a.not();
            vec![]
        }
        (b'a', b'S') => {
            st.a.shift_start(x[0] as usize);
            vec![]
        }
        (b'a', b'E') => {
            st.a.shift_end(x[0] as usize);
            vec![]
        }
        (b'a', b'L') => {
            st.a.rotate_left(x[0] as usize);
            vec![]
        }
        (b'a', b'Q') => {
            st.a.rotate_right(x[0] as usize);
            vec![]
        }
        (b'a', b'c') => vec![
            st.a.count_ones() as u64,
            st.a.count_zeros() as u64,
            st.a.any() as u64,
            st.a.all() as u64,
            st.a.not_any() as u64,
            st.a.not_all() as u64,
            st.a.some() as u64,
        ],
        (b'a', b'F') => vec![
            opt(st.a.first_one()),
            opt(st.a.first_zero()),
            opt(st.a.last_one()),
            opt(st.a.last_zero()),
            st.a.leading_ones() as u64,
            st.a.leading_zeros() as u64,
            st.a.trailing_ones() as u64,
            st.a.trailing_zeros() as u64,
        ],
        (b'a', b'x') => {
            st.b = st.a.split_off(x[0] as usize);
            vec![]
        }
        (b'a', b'a') => {
            st.a.append(&mut st.b);
            vec![]
        }
        (b'a', b'X') => {
            st.a.extend_from_bitslice(&st.b);
            vec![]
        }
        (b'a', b'&') => {
            st.a.bitand_assign(&st.b);
            vec![]
        }
        (b'a', b'|') => {
            st.a.bitor_assign(&st.b);
            vec![]
        }
        (b'a', b'^') => {
            st.a.bitxor_assign(&st.b);
            vec![]
        }
        (b'b', b's') => {
            st.b = BitVec::new();
            let mut k = 1;
            while k <= x[0] as usize {
                st.b.push(x[k] == 1);
                k += 1;
            }
            vec![]
        }
        (b'b', b'l') => digest(&st.b),
        (b'f', b'v') => {
            let mut words: std::vec::Vec<u32> = std::vec::Vec::new();
            let mut k = 1;
            while k <= x[0] as usize {
                words.push(x[k] as u32);
                k += 1;
            }
            st.a = BitVec::from_vec(words);
            vec![]
        }
        (b'f', b'i') => {
            let n = st.a.len();
            let a = std::mem::replace(&mut st.a, BitVec::new());
            let words = a.into_vec();
            let mut out = std::vec::Vec::new();
            let mut k = 0;
            while k < words.len() {
                out.push(words[k] as u64);
                k += 1;
            }
            st.a = BitVec::from_vec(words);
            st.a.truncate(n);
            out
        }
        (b'w', b's') => {
            st.src = std::vec::Vec::new();
            let mut k = 1;
            while k <= x[0] as usize {
                st.src.push(x[k] as u8);
                k += 1;
            }
            vec![]
        }
        (b'w', b'z') => {
            st.t = x[0];
            st.o = x[1];
            st.raw = std::vec::Vec::new();
            let mut k = 3;
            while k < 3 + x[2] as usize {
                st.raw.push(x[k]);
                k += 1;
            }
            memory(st, b'z', &[])
        }
        (b'w', op) => memory(st, op, x),
        (b'a', b'l') => digest(&st.a),
        _ => vec![u64::MAX],
    }
}

// The numbers from `at` up to the colon or the end of the line, and where they stop.
fn numbers(data: &[u8], mut at: usize) -> (std::vec::Vec<u64>, usize) {
    let mut out = std::vec::Vec::new();
    loop {
        while data[at] == b' ' {
            at += 1;
        }
        if data[at] == b':' || data[at] == b'\n' {
            return (out, at);
        }
        let mut value: u64 = 0;
        while data[at] != b' ' && data[at] != b'\n' {
            value = value * 10 + (data[at] - b'0') as u64;
            at += 1;
        }
        out.push(value);
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut st = State { a: BitVec::new(), b: BitVec::new(), raw: std::vec::Vec::new(), t: 0, o: 0, src: std::vec::Vec::new() };
    let mut passed = 0u64;
    let mut failed = 0u64;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let op = &data[from..from + 2];
        let (args, colon) = numbers(&data, from + 2);
        let (expected, end) = numbers(&data, colon + 1);
        let results = answer(&mut st, op, &args);
        if results == expected {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}, {}: {:?} and not {:?}", line, op[0] as char, results, expected);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
