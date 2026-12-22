// Copyright 2026 The bitvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `bitvec` 1.1.1, on `BitVec<usize, Lsb0>`.
//!
//! A case is a line `OP ARGS : RESULTS`, all numbers in base 10. A bit is 0 or 1. An optional value is 0 for `None`,
//! and the value plus 1 for `Some`. A list of bits is given by its length and a digest, as `mix` makes it. The cases
//! act on two vectors, `a` and `b`. The operations on `a`:
//!
//! - `az` new vectors `a` and `b`; `ap B` push; `ao` pop; `ai I B` insert; `ar I` remove; `as I B` set; `aR I B` replace;
//!   `aw I J` swap; `ag I` get; `at N` truncate; `ae N B` resize; `af B` fill; `an` not
//! - `aS N` shift_start; `aE N` shift_end; `aL N` rotate_left; `aQ N` rotate_right
//! - `ac` count_ones, count_zeros, any, all, not_any, not_all and some
//! - `aF` first_one, first_zero, last_one, last_zero, leading_ones, leading_zeros, trailing_ones and trailing_zeros
//! - `ax I` split_off, whose result becomes `b`; `aa` append `b`, which empties it; `aX` extend_from_bitslice of `b`
//! - `a&`, `a|`, `a^` the operation with `b`, in place
//! - `bs N B...` makes `b` the N bits that follow
//! - `al` the length and digest of `a`, and `bl` of `b`
//! - `fv N W...` makes `a` the bits of the N words of 32 bits that follow (`from_vec`), and `fi` gives the words of
//!   `a` (`into_vec`, its bits past the end set to 0 first)
//!
//! Then the bits of words of memory, `BitSlice` (`view_bits`) and `&mut BitSlice` (`view_bits_mut`): `wz T O N W...`
//! makes the memory the N words that follow, of type T (0 for `u8`, 1 `u16`, 2 `u32`, 3 `u64`) in order O (0 for
//! `Lsb0`, 1 for `Msb0`), and gives the digest of all its bits; `ws N B...` makes the source the N bytes that follow,
//! read as `Lsb0`. Each operation on the memory acts on its bits from F to before T:
//!
//! - `wv F T M G` the length, digest, count_ones, first, last and get(G); 1 and load_le and load_be if there are 1 to
//!   64 bits, else 0 0 0; and the digests of the two halves of split_at(M)
//! - `we F T S L` whether they equal the L bits of the source from S
//! - `wS F T I B` set; `wF F T B` fill; `wC F T S` clone_from_bitslice of the source's bits from S (the port's
//!   `copy_from_bitslice` takes any words and order, as this does); `wL F T V` store_le
//!   and `wB F T V` store_be; each gives the digest of all the bits of the memory after it

use bitvec::field::BitField;
use bitvec::prelude::*;
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn mix(digest: u64, x: u64) -> u64 {
    (digest ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23)
}

fn digest<T: BitStore, O: BitOrder>(bits: &BitSlice<T, O>) -> [u64; 2] {
    let mut d = 0;
    for bit in bits.iter().by_vals() {
        d = mix(d, bit as u64);
    }
    [bits.len() as u64, d]
}

fn bit(v: Option<bool>) -> u64 {
    match v {
        Some(true) => 2,
        Some(false) => 1,
        None => 0,
    }
}

// A range of the `len` bits of the memory, from `f` to before `t`.
fn range(random: &mut Random, len: u64) -> (u64, u64) {
    let f = random.below(len + 1);
    let t = f + random.below(len - f + 1);
    (f, t)
}

// A range of 1 to 64 of the `len` bits, if there are any.
fn field_range(random: &mut Random, len: u64) -> (u64, u64) {
    let n = 1 + random.below(len.min(64));
    let f = random.below(len - n + 1);
    (f, f + n)
}

// One operation on the bits of `words`, in the order `O`.
fn on_words<T: BitStore, O: BitOrder>(words: &mut [T], src: &[u8], random: &mut Random, out: &mut Vec<u8>)
where
    BitSlice<T, O>: BitField,
{
    let len = words.view_bits::<O>().len() as u64;
    let source = src.view_bits::<Lsb0>();
    let whole = |words: &[T]| digest(words.view_bits::<O>());
    match random.below(7) {
        0 => {
            let (f, t) = range(random, len);
            let m = random.below(t - f + 1);
            let g = random.below(t - f + 3);
            let bits = &words.view_bits::<O>()[f as usize..t as usize];
            let d = digest(bits);
            let n = bits.len() as u64;
            let (le, be) = if (1..=64).contains(&n) { (bits.load_le::<u64>(), bits.load_be::<u64>()) } else { (0, 0) };
            let (left, right) = bits.split_at(m as usize);
            let (dl, dr) = (digest(left), digest(right));
            line(
                out,
                "wv",
                &[f, t, m, g],
                &[
                    n,
                    d[0],
                    d[1],
                    bits.count_ones() as u64,
                    bit(bits.first().map(|b| *b)),
                    bit(bits.last().map(|b| *b)),
                    bit(bits.get(g as usize).map(|b| *b)),
                    (1..=64).contains(&n) as u64,
                    le,
                    be,
                    dl[0],
                    dl[1],
                    dr[0],
                    dr[1],
                ],
            );
        }
        1 => {
            let (f, t) = range(random, len);
            let l = (t - f + random.below(2)).min(source.len() as u64);
            let s = random.below(source.len() as u64 - l + 1);
            let same = words.view_bits::<O>()[f as usize..t as usize] == source[s as usize..(s + l) as usize];
            line(out, "we", &[f, t, s, l], &[same as u64]);
        }
        2 if len > 0 => {
            let (f, t) = field_range(random, len);
            let i = random.below(t - f);
            let b = random.below(2);
            words.view_bits_mut::<O>()[f as usize..t as usize].set(i as usize, b == 1);
            line(out, "wS", &[f, t, i, b], &whole(words));
        }
        3 => {
            let (f, t) = range(random, len);
            let b = random.below(2);
            words.view_bits_mut::<O>()[f as usize..t as usize].fill(b == 1);
            line(out, "wF", &[f, t, b], &whole(words));
        }
        4 => {
            let (f, t) = range(random, len.min(source.len() as u64));
            let s = random.below(source.len() as u64 - (t - f) + 1);
            words.view_bits_mut::<O>()[f as usize..t as usize].clone_from_bitslice(&source[s as usize..(s + t - f) as usize]);
            line(out, "wC", &[f, t, s], &whole(words));
        }
        5 | 6 if len > 0 => {
            let (f, t) = field_range(random, len);
            let v = random.next();
            let bits = &mut words.view_bits_mut::<O>()[f as usize..t as usize];
            let op = if random.below(2) == 0 {
                bits.store_le::<u64>(v);
                "wL"
            } else {
                bits.store_be::<u64>(v);
                "wB"
            };
            line(out, op, &[f, t, v], &whole(words));
        }
        _ => line(out, "wl", &[], &whole(words)),
    }
}

// Random words of `width` bits.
fn words_of(random: &mut Random, n: u64, width: u32) -> Vec<u64> {
    (0..n).map(|_| if width == 64 { random.next() } else { random.next() % (1u64 << width) }).collect()
}

fn opt(v: Option<usize>) -> u64 {
    match v {
        Some(x) => x as u64 + 1,
        None => 0,
    }
}

fn line(out: &mut Vec<u8>, op: &str, args: &[u64], results: &[u64]) {
    out.extend_from_slice(op.as_bytes());
    for a in args {
        write!(out, " {}", a).unwrap();
    }
    out.extend_from_slice(b" :");
    for r in results {
        write!(out, " {}", r).unwrap();
    }
    out.push(b'\n');
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let rounds: u64 = std::env::args().nth(2).map(|s| s.parse().unwrap()).unwrap_or(400);
    let mut random = Random { state: 2026 };
    let mut out = Vec::new();

    for _ in 0..rounds {
        let mut a: BitVec<usize, Lsb0> = BitVec::new();
        let mut b: BitVec<usize, Lsb0> = BitVec::new();
        line(&mut out, "az", &[], &[]);
        // Some rounds keep to mostly ones, some to mostly zeros, so that the searches find something late.
        let bias = random.below(3);
        for _ in 0..200 {
            let bit = match bias {
                0 => random.below(2) == 1,
                1 => random.below(8) != 0,
                _ => random.below(8) == 0,
            };
            let x = bit as u64;
            let len = a.len() as u64;
            match random.below(28) {
                0..=4 => {
                    a.push(bit);
                    line(&mut out, "ap", &[x], &[]);
                }
                5 => line(&mut out, "ao", &[], &[opt(a.pop().map(|b| b as usize))]),
                6 => {
                    let i = random.below(len + 1);
                    a.insert(i as usize, bit);
                    line(&mut out, "ai", &[i, x], &[]);
                }
                7 if len > 0 => {
                    let i = random.below(len);
                    line(&mut out, "ar", &[i], &[a.remove(i as usize) as u64]);
                }
                8 if len > 0 => {
                    let i = random.below(len);
                    a.set(i as usize, bit);
                    line(&mut out, "as", &[i, x], &[]);
                }
                9 if len > 0 => {
                    let i = random.below(len);
                    line(&mut out, "aR", &[i, x], &[a.replace(i as usize, bit) as u64]);
                }
                10 if len > 0 => {
                    let (i, j) = (random.below(len), random.below(len));
                    a.swap(i as usize, j as usize);
                    line(&mut out, "aw", &[i, j], &[]);
                }
                11 => {
                    let i = random.below(len + 3);
                    line(&mut out, "ag", &[i], &[opt(a.get(i as usize).map(|b| *b as usize))]);
                }
                12 => {
                    let n = random.below(len + 10);
                    a.truncate(n as usize);
                    line(&mut out, "at", &[n], &[]);
                }
                13 => {
                    let n = random.below(len + 70);
                    a.resize(n as usize, bit);
                    line(&mut out, "ae", &[n, x], &[]);
                }
                14 if random.below(4) == 0 => {
                    a.fill(bit);
                    line(&mut out, "af", &[x], &[]);
                }
                15 => {
                    a = !a;
                    line(&mut out, "an", &[], &[]);
                }
                16 => {
                    let n = random.below(len + 1);
                    match random.below(4) {
                        0 => {
                            a.shift_start(n as usize);
                            line(&mut out, "aS", &[n], &[]);
                        }
                        1 => {
                            a.shift_end(n as usize);
                            line(&mut out, "aE", &[n], &[]);
                        }
                        2 => {
                            a.rotate_left(n as usize);
                            line(&mut out, "aL", &[n], &[]);
                        }
                        _ => {
                            a.rotate_right(n as usize);
                            line(&mut out, "aQ", &[n], &[]);
                        }
                    }
                }
                17 => line(
                    &mut out,
                    "ac",
                    &[],
                    &[
                        a.count_ones() as u64,
                        a.count_zeros() as u64,
                        a.any() as u64,
                        a.all() as u64,
                        a.not_any() as u64,
                        a.not_all() as u64,
                        a.some() as u64,
                    ],
                ),
                18 => line(
                    &mut out,
                    "aF",
                    &[],
                    &[
                        opt(a.first_one()),
                        opt(a.first_zero()),
                        opt(a.last_one()),
                        opt(a.last_zero()),
                        a.leading_ones() as u64,
                        a.leading_zeros() as u64,
                        a.trailing_ones() as u64,
                        a.trailing_zeros() as u64,
                    ],
                ),
                19 => {
                    let i = random.below(len + 1);
                    b = a.split_off(i as usize);
                    line(&mut out, "ax", &[i], &[]);
                }
                20 if a.len() < 400 => {
                    a.append(&mut b);
                    line(&mut out, "aa", &[], &[]);
                }
                21 if a.len() < 400 => {
                    a.extend_from_bitslice(&b);
                    line(&mut out, "aX", &[], &[]);
                }
                22 => {
                    let op = random.below(3);
                    match op {
                        0 => *a.as_mut_bitslice() &= b.as_bitslice(),
                        1 => *a.as_mut_bitslice() |= b.as_bitslice(),
                        _ => *a.as_mut_bitslice() ^= b.as_bitslice(),
                    }
                    line(&mut out, ["a&", "a|", "a^"][op as usize], &[], &[]);
                }
                23 => {
                    let n = random.below(140);
                    b = BitVec::new();
                    let mut args = vec![n];
                    for _ in 0..n {
                        let bit = random.below(2) == 1;
                        b.push(bit);
                        args.push(bit as u64);
                    }
                    line(&mut out, "bs", &args, &[]);
                }
                24 => line(&mut out, "bl", &[], &digest(&b)),
                26 => {
                    let n = random.below(6);
                    let words: Vec<u32> = words_of(&mut random, n, 32).iter().map(|&w| w as u32).collect();
                    let mut args = vec![n];
                    args.extend(words.iter().map(|&w| w as u64));
                    a = BitVec::<u32, Lsb0>::from_vec(words).iter().by_vals().collect();
                    line(&mut out, "fv", &args, &[]);
                }
                27 => {
                    let mut c: BitVec<u32, Lsb0> = a.iter().by_vals().collect();
                    c.set_uninitialized(false);
                    let words: Vec<u64> = c.into_vec().iter().map(|&w| w as u64).collect();
                    line(&mut out, "fi", &[], &words);
                }
                _ => line(&mut out, "al", &[], &digest(&a)),
            }
        }
        line(&mut out, "al", &[], &digest(&a));
    }
    for _ in 0..rounds {
        let t = random.below(4);
        let o = random.below(2);
        let width = [8, 16, 32, 64][t as usize];
        let n = random.below(7);
        let raw = words_of(&mut random, n, width);
        let src: Vec<u8> = words_of(&mut random, 50, 8).iter().map(|&b| b as u8).collect();
        let mut args = vec![50];
        args.extend(src.iter().map(|&b| b as u64));
        line(&mut out, "ws", &args, &[]);
        let mut args = vec![t, o, n];
        args.extend(raw.iter());
        macro_rules! run {
            ($t:ty) => {{
                let mut words: Vec<$t> = raw.iter().map(|&w| w as $t).collect();
                let all = if o == 0 { digest(words.view_bits::<Lsb0>()) } else { digest(words.view_bits::<Msb0>()) };
                line(&mut out, "wz", &args, &all);
                for _ in 0..30 {
                    if o == 0 {
                        on_words::<$t, Lsb0>(&mut words, &src, &mut random, &mut out);
                    } else {
                        on_words::<$t, Msb0>(&mut words, &src, &mut random, &mut out);
                    }
                }
            }};
        }
        match t {
            0 => run!(u8),
            1 => run!(u16),
            2 => run!(u32),
            _ => run!(u64),
        }
    }
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).expect("the folder of the file to write");
    }
    std::fs::write(&path, &out).expect("the file to write");
    let cases = out.iter().filter(|&&c| c == b'\n').count();
    println!("oracle: {} cases in {}", cases, path);
}
