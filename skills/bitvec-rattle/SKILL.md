---
name: bitvec-rattle
description: "Use bitvec-rattle, a proved growable vector of bits for Rattle with the methods of the Rust crate bitvec's BitVec: get, set, push, insert, remove, counts, searches such as first_one and trailing_zeros, shifts, rotations and bit operations with another vector; and views of the bits of words (u8 to u64, Lsb0 or Msb0) to read, load, set, fill, copy and store. Use when Rattle code (.rt files) needs a bitmap, a set of flags or a free list, when porting Rust code that uses `bitvec`, or when a proof has to say which bits are set."
license: GPL-3.0-only
---

# bitvec-rattle

A `BitVec` is a list of bits that can grow. The contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bitvec-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/bitvec-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bitvec_rattle")
   local_path_override(module_name = "bitvec_rattle", path = "../bitvec-rattle")
   ```

3. Add `"@bitvec_rattle//bitvec"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use bitvec::BitVec;

let mut map = BitVec::repeat(false, 64);    // 64 zeros
map.set(3, true);                           // panics past the end, as in the crate
map.get(3);                                 // Some(true); None past the end
map.first_zero();                           // Some(0)
map.count_ones();                           // 1
let mut other = BitVec::repeat(true, 10);
map.bitand_assign(&other);                  // bits past other's end become 0
map = map.not();                            // flips each bit; it takes the vector by value
map.shift_start(2);                         // the bits move toward index 0, and zeros fill the end
let view = map.as_bitslice();               // a view of all the bits; it borrows the words
let (front, back) = view.split_at(8);       // two views of the same words; panics past the end
front.load_le();                            // the 8 bits as a u64, the first one lowest
back.slice(0, 4).iter_ones();               // a Vec of the indices of the ones, in order

use bitvec::{view_bits, view_bits_mut, Lsb0, Msb0};

let mut bytes: Vec<u8> = vec![0, 0, 0];
{
    let mut bits = view_bits_mut::<u8, Msb0>(&mut bytes).slice(4, 20);   // 16 bits from bit 4, to write
    bits.store_be(0xabcd);                  // as the crate's BitField does it
    bits.set(0, false);
}
let read = view_bits::<u8, Msb0>(&bytes);   // all 24 bits, to read; a view is Copy
read.slice(4, 20).load_be();                // 0x2bcd
```

- **A `BitVec` is `BitVec<u32, Lsb0>`.** The views `BitSlice<T, O>` and `BitSliceMut<T, O>` take words `u8`, `u16`,
  `u32`, `u64` or `usize`, in the order `Lsb0` or `Msb0`. `slice(from, to)` stands for `bits[from..to]`, and a
  `BitSliceMut` is the crate's `&mut BitSlice`: `slice` takes it by value.
- `BitSliceMut::copy_from_bitslice` takes a view of any words and order, as the crate's `clone_from_bitslice` does.
- The crate's operators `&=`, `|=`, `^=` and `!` are the methods `bitand_assign`, `bitor_assign`, `bitxor_assign` and
  `not`.
- `shift_start` and `shift_end` are the crate's newer names of `shift_left` and `shift_right`.

## Prove with it

A proof sees a `BitVec` as `List Bool`, the first bit at index 0. `has bits i` is the bit at `i`, or `false` past the
end.

| After | The fact is |
|:--|:--|
| `v.get(i)` | `result ≡ get_elem? v.now i` |
| `v.set(i, x)` | `v.new ≡ set v.old i x`, and `i < length v.old` |
| `v.push(x)`, `v.insert(i, x)` | `v.new ≡ v.old ++ [ x ]`, `v.new ≡ take i v.old ++ x ∷ drop i v.old` |
| `v.remove(i)` | `result ≡ has v.old i` and `v.new ≡ take i v.old ++ drop (i + 1) v.old` |
| `v.count_ones()` | `result ≡ ones v.now` |
| `v.first_zero()` | `result ≡ first_index false v.now`, and `result ≡ Some i → i < length v.now` |
| `v.last_one()` | `result ≡ last_index true v.now`, and the same bound |
| `v.bitand_assign(&w)` | `v.new ≡ zipped and v.old w.now (length v.old)` |
| `v.rotate_left(k)` | `v.new ≡ drop k v.old ++ take k v.old` |
| `v.as_bitslice()` | `result ≡ v.now`: a view is the list of its bits too |
| `s.split_at(m)` | `result.0 ≡ take m s.now × result.1 ≡ drop m s.now`, and `m ≤ length s.now` |
| `s.slice(a, b)` | `result ≡ take (b - a) (drop a s.now)`, and `a ≤ b × b ≤ length s.now` |
| `s.load_le()` | `result ≡ packed (field msb false width s.now.1 s.now.0) (length s.now.0)`, and `0 < length s.now.0 ≤ 64` |
| `view_bits::<T, O>(w)` | `result ≡ (view (reader width digit_of place w.now) 0 (width * length w.now), 0)` |
| `m.fill(x)`, `m.set(i, x)` | `whole new ≡ spliced (whole old) m.old.1 (table m.old.2 (λ _. x))`; `whole new ≡ set (whole old) (m.old.1 + i) x` |
| `m.copy_from_bitslice(&s)` | `whole new ≡ spliced (whole old) m.old.1 s.now.0`, and the lengths are equal |

A view's model is a pair: `s.now.0` is the list of its bits, and `s.now.1` the index of the first one in its word. A
`BitSliceMut`'s model is `(words, start, len)`, with `words.old` the words now and `words.new` at the end of the loan;
`whole` is the list of all their bits. A write keeps `start`, `len`, the length of the words and `words.new`.

`first_index`, `last_index`, `zipped`, `has`, `ones`, `whole`, `spliced`, `field` and the others are in
`Rattle.bitvec.specs`. `first_in` and
`last_below`, which define the searches, recur on a count of indices, so a proof by induction on that count is easy.
Import them in a clause with `ghost { from Rattle.bitvec.specs use first_index };`.

## When the build fails

- An open goal names the step and the facts it may use. A `set` needs `i < length v.old`: it comes from `len()`, or
  from the bound that the searches give.
- `bazel run //PACKAGE:NAME.dev` lists open goals faster than a build, but gives no verdict. Only `bazel build` does.
- Rattle's own skills, `rattle` and `antt`, help with the language and the proofs.
