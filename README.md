<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bitvec-rattle</h1>

<p align="center">
  <strong>A growable vector of bits, proved correct</strong>
  <br />
  The <code>BitVec</code> of the Rust crate <a href="https://github.com/ferrilab/bitvec"><code>bitvec</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20bitvec%201.1.1-93%2C600%20cases-blue" alt="tested against bitvec 1.1.1: 93,600 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/ferrilab/bitvec"><img src="https://img.shields.io/badge/port%20of-bitvec-dea584?logo=rust&amp;logoColor=white" alt="port of: bitvec" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> - **Proved:** the crate's `BitVec` in the order `Lsb0` with its main methods, and `from_vec` and `into_vec`;
>   `BitSlice<T, O>`, a view of words of `u8`, `u16`, `u32`, `u64` or `usize` in the order `Lsb0` or `Msb0`, from
>   `view_bits`, with `get`, `first`, `last`, ranges (`slice`), `split_at`, `count_ones`, `==`, `to_bitvec`,
>   `iter_ones`, `iter_zeros`, `load_le` and `load_be`; the mutable view from `view_bits_mut`, with `set`, `fill`,
>   `copy_from_bitslice` (also between views that start at other places in their words) and `store_le` and `store_be`,
>   each changing the bits of the view and no other bit of the memory; `&=`, `|=` and `^=` on whole words.
> - **Only tested:** that `load` and `store` are each other's inverse; the tests compare `BitVec` and both views with
>   the crate.
> - **Missing:** `BitVec<T, O>` for other words and orders (only the views are generic), `chunks`, `windows`,
>   `BitArray`, `BitBox`, the macros, `iter_mut`; see [What is missing](#what-is-missing).
> - **Limits:** a `BitVec` keeps its bits in `u32` words, the first bit lowest. The writes of the mutable view, the
>   loads and stores, `last_one`, `last_zero` and the counts on a view work one bit at a time.

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

A `BitVec` is a list of bits that can grow, kept 32 to a word. Each method says in its contract what it does to the
list, so a proof about a program that uses it can reason about bits, and not about words and masks.

```rust
use bitvec::BitVec;

// A map of the blocks of a disk: 1 for each block in use.
let mut map = BitVec::repeat(false, 40);
map.set(0, true);
map.set(1, true);
assert!(map.first_zero() == Some(2));
assert!(map.count_ones() == 2 && map.leading_ones() == 2);

let mut bad = BitVec::repeat(false, 40);
bad.set(1, true);
let mut good = bad.not();
good.bitand_assign(&map);                   // in use, and not bad
assert!(good.count_ones() == 1);

map.rotate_left(1);
assert!(map.get(0) == Some(true) && map.get(1) == Some(false) && map.get(39) == Some(true));
```

| Claim | Basis |
|:--|:--|
| Each method gives the bits and the result that its contract says, about the list of the bits | **Proved** |
| The searches, `first_one` to `trailing_zeros`, find the first or the last such bit | **Proved** |
| The bit operations treat a shorter `other` as ending in zeros, as the crate does | **Proved** |
| A write through a mutable view changes the bits of the view, and no other bit of the memory | **Proved** |
| `load_le`, `load_be`, `store_le` and `store_be` put the bits where the crate's `BitField` does, by the words they lie in | **Proved**, against a definition; **tested** against the crate |
| It gives the same answers as the Rust crate, in 93,600 cases | **Tested** |
| `push` and `count_ones` are about as fast as the crate's; the searches and bit operations are 12 to 56 times slower | **Measured**, on one machine |

**Related work.** [bit-vec-rattle](https://github.com/jiayaoqijia/bit-vec-rattle) has a proved `BitVec` with the
interface of the Rust crate `bit-vec`. This port keeps its bits in that one, and gives it the names and the behaviour of
`bitvec`.

## Features

- **`BitVec`**, with the crate's names: `repeat`, `get`, `set`, `replace`, `swap`, `push`, `pop`, `insert`, `remove`,
  `resize`, `truncate`, `split_off`, `append`, `extend_from_bitslice` and `fill`.
- **Searches and counts**: `first_one`, `first_zero`, `last_one`, `last_zero`, `leading_ones` and the like,
  `count_ones`, `count_zeros`, `any`, `all`, `not_any`, `not_all` and `some`.
- **Moving the bits**: `shift_start`, `shift_end`, `rotate_left` and `rotate_right`.
- **Bit operations** with another vector: `bitand_assign`, `bitor_assign`, `bitxor_assign` and `not`, a word at a time.
- **`BitSlice<T, O>`**: a view of borrowed words from a bit `start` on, `len` bits long, from `view_bits` over a slice
  of `u8`, `u16`, `u32`, `u64` or `usize` in the order `Lsb0` or `Msb0`, or from `BitVec::as_bitslice`, with `len`,
  `get`, `first`, `last`, `slice`, `split_at`, `count_ones`, `eq` (also between other words and orders), `to_bitvec`,
  `iter_ones`, `iter_zeros`, `load_le` and `load_be`.
- **`BitSliceMut<T, O>`**, the crate's `&mut BitSlice`: from `view_bits_mut`, with `slice`, `set`, `fill`,
  `copy_from_bitslice`, `store_le` and `store_be`. Its contract states every bit of the words after a write.
- **`BitVec::from_vec` and `into_vec`**: the bits are exactly those of the words.
- **`==` and ordering** as of lists of bits, with the laws of `Eq` and `Ord` proved.
- **No `unsafe`** and no axioms.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/bitvec-rattle.git
cd bitvec-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/bitvec.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/bitvec.txt

# The benchmark, here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which takes about half an hour on 8 cores. This
library's own proofs, with those of `bit_vec`, take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bitvec_rattle")
local_path_override(module_name = "bitvec_rattle", path = "../bitvec-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bitvec_rattle//bitvec",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a `BitVec` as
the list of its bits, the first at index 0. So `insert` says:

```
self.new ≡ take index self.old ++ value ∷ drop index self.old
```

and [`bitvec/specs`](bitvec/specs/Lib.antt) defines the searches and the bit operations, each by a short recursion. A
missing bit, past the end, reads as 0:

```
first_in bit bits start (suc n) =                 -- the first of n indices from start whose bit is bit
    cond (matches (has bits start) bit) (just start) (first_in bit bits (suc start) n)
first_index bit bits = first_in bit bits 0 (length bits)

zipped on_bits xs ys (suc n) =                    -- the first n bits of xs and ys, two at a time
    zipped on_bits xs ys n ++ [ on_bits (has xs n) (has ys n) ]
```

`bitand_assign` then says `self.new ≡ zipped and self.old other.now (length self.old)`.

```mermaid
flowchart LR
    src["<b>bitvec/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>bitvec/specs</b><br/>lists of bits"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>bitvec/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `new`, `with_capacity`, `repeat`, `len`, `is_empty`, `capacity` | No bits, or `len` copies of one; the number of bits; whether it is 0; at least that many |
| `get`, `set`, `replace`, `swap` | The bit at an index, or `None` past the end; the list with one or two bits changed, and the old bit |
| `push`, `pop`, `insert`, `remove` | The bit added or taken out, and the rest in order |
| `truncate`, `resize`, `clear`, `fill`, `not` | The first bits, padded with copies of `value`; none; all one bit; each bit flipped |
| `split_off`, `append`, `extend_from_bitslice` | The two parts, or the two lists joined; `append` leaves `other` empty |
| `count_ones`, `count_zeros`, `any`, `all`, `not_any`, `not_all`, `some` | The numbers of ones and zeros, and whether there is a one, a zero, or both |
| `first_one`, `first_zero`, `last_one`, `last_zero` | The index of the first or last such bit, below the length, or `None` |
| `leading_ones` and `_zeros`, `trailing_ones` and `_zeros` | How many bits at the start or the end are the same |
| `shift_start`, `shift_end` | The bits moved by `by` places, with zeros where they left |
| `rotate_left`, `rotate_right` | The first or last `by` bits moved to the other end |
| `bitand_assign`, `bitor_assign`, `bitxor_assign` | Each bit with the bit of `other` at the same index, or with 0 past its end |
| `==`, `cmp` | Equality and the order of lists of bits, with the laws of `Eq` and `Ord` |
| `as_bitslice` | A view of all the bits |
| `BitSlice::get`, `first`, `last`, `len` | The bit at an index, the first or last bit, or `None`; how many bits |
| `BitSlice::slice`, `split_at` | The bits from `from` to before `to`; the bits before and from `mid`; they panic only out of range |
| `BitSlice::count_ones`, `eq`, `to_bitvec` | The number of ones; whether two views have the same bits; a vector of the bits |
| `BitSlice::iter_ones`, `iter_zeros` | The indices of the ones or the zeros, in order |
| `BitSlice::load_le`, `load_be` | The bits as a `u64`, as the crate's `BitField` makes it (see below); they panic only for no bits or more than 64 |
| `view_bits`, `from_vec`, `into_vec` | All the bits of the words, `width` to a word, in the order of `O`; the words of a vector, with 0s past its end |
| `view_bits_mut`, `BitSliceMut::slice`, `as_bitslice` | The same, to write; a part of it; the bits it has now |
| `BitSliceMut::set`, `fill`, `copy_from_bitslice` | The bits of all the words afterwards: the old ones, with one bit, every bit of the view, or the view set to the other's bits; `copy_from_bitslice` panics only for two lengths |
| `BitSliceMut::store_le`, `store_be` | The same, with the view set to the digits of the number; they panic only for no bits or more than 64 |

**Words and orders.** A trait `BitStore` gives a word's width and its digits, and `BitOrder` gives the digit of a word
that bit `i` is: `i` in `Lsb0`, and `width - 1 - i` in `Msb0`. Its law, which each order proves, says that two bits of a
word are never one digit. A view's contract is then the list `table len λ i. read (start + i)`, where bit `k` of the
memory is digit `place width (k % width)` of word `k / width`. A write's contract is in terms of all the bits of the
memory: `whole new ≡ spliced (whole old) start bits`, the old list with the `len` bits from `start` replaced.

**Loads and stores.** The crate's `BitField` does not just read the bits in order. It cuts the view at the ends of
words, makes a number of each piece (the first bit lowest in `Lsb0`, highest in `Msb0`), and puts the piece of the
first word lowest (`load_le`) or highest (`load_be`). `specs.source` says which bit lands at each digit, and
`specs.target` is the way back, for `store`. That `target` undoes `source` is tested, not proved.

Nothing panics, except where the crate panics too: an index past the end for `set`, `replace`, `swap`, `insert` and
`remove`, and a count past the length for `split_off`, the shifts and the rotations. A push panics only when there are
`usize::MAX` bits. `view_bits` and `view_bits_mut` panic only when the words hold more bits than a `usize` counts,
and `from_vec` likewise. Every call ends.

[`example`](example) has a function `allocate` that takes the first free block of a map, with a contract that says
which block and what is marked. The tactic proves it from the contracts of `first_zero` and `set`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts and the definitions.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`bitvec/src`](bitvec/src), and the definitions in
  [`bitvec/specs`](bitvec/specs) and in `bit_vec/specs` that they name.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library (here those of `Vec`), and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes and what can be learnt from its timing.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `bitvec` | 788 | 312 | 1,321 |
| `bit_vec`, copied from bit-vec-rattle | 828 | 561 | 3,380 |

Contracts are the clauses and ghost members in the code, with the files of `specs`. The views took most of the new
proofs: that a write of one bit through `put` changes that bit of the memory and no other (from the law of the order),
and that a loop of such writes splices the view into the old bits.

The words, and most of the methods, are those of bit-vec-rattle's `BitVec`, which this port wraps. Its contracts say
what each one does to the list of bits, so the methods here that only call one need no proof of their own. The new parts
are the searches, the shifts and rotations, and the bit operations: each loop has a short invariant, and its proof is a
few lines.

## Design

**Storage.** The bits are in a `Vec<u32>`, 32 to a word, the first one lowest, as in `bit_vec`. The bits past the end
of the last word are 0, which that package proves.

```mermaid
flowchart LR
    subgraph words["BitVec of 37 bits"]
        direction LR
        w0["word 0<br/>bits 0 to 31"] --- w1["word 1<br/>bits 32 to 36, then 0s"]
    end
    words --> list["the list of 37 bits"]
    classDef full fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class w0,w1 full
```

**The order.** The crate has orders `Lsb0` and `Msb0` of the bits in a word, and words of each width. A `BitVec` here is
always `BitVec<u32, Lsb0>`: its words are those of `bit_vec`, whose proofs are about 32 bits, the first one lowest, and
making it generic would mean proving `bit_vec` again. The views are generic over both.

**Views.** A `BitSlice` borrows words, with the index of its first bit and its length, as the crate's does. Its contract
sees the list of its bits, with the index of the first one in its word, which the loads need; a field invariant says
that the bits lie inside the words. A range or a split makes a new view of the same words and moves no bit. A
`BitSliceMut` holds the `&mut` of the words, and its contract sees them as they are now and at the end of the loan, so a
write states the new bits of every word, inside the view and outside it.

**Speed.** `&=`, `|=` and `^=` join the words of the two vectors, after cutting the other one, or adding zeros to it,
to the same length. `first_one` and `first_zero` pass over a word at once when it has no bit they look for. The
[benchmarks](#benchmarks) show the cost of the rest.

## API

| Group | Available |
|:--|:--|
| Making one | `new`, `with_capacity`, `repeat`, `clone`, `default` |
| Size | `len`, `is_empty`, `capacity` |
| One bit | `get`, `set`, `replace`, `swap`, `push`, `pop`, `insert`, `remove` |
| The whole vector | `truncate`, `clear`, `resize`, `append`, `extend_from_bitslice`, `split_off`, `fill`, `not` |
| Counting | `count_ones`, `count_zeros`, `any`, `all`, `not_any`, `not_all`, `some` |
| Searching | `first_one`, `first_zero`, `last_one`, `last_zero`, `leading_ones`, `leading_zeros`, `trailing_ones`, `trailing_zeros` |
| Moving | `shift_start`, `shift_end`, `rotate_left`, `rotate_right` |
| With another | `bitand_assign`, `bitor_assign`, `bitxor_assign`, `==`, `cmp` |
| Words | `from_vec`, `into_vec`, `view_bits`, `view_bits_mut`; `u8`, `u16`, `u32`, `u64`, `usize`; `Lsb0`, `Msb0` |
| `BitSlice` | `as_bitslice`, `len`, `is_empty`, `get`, `first`, `last`, `slice`, `split_at`, `count_ones`, `eq`, `to_bitvec`, `iter_ones`, `iter_zeros`, `load_le`, `load_be` |
| `BitSliceMut` | `len`, `as_bitslice`, `slice`, `set`, `fill`, `copy_from_bitslice`, `store_le`, `store_be` |

### What is missing

- `BitVec<T, O>` for other words and orders: a `BitVec` is `BitVec<u32, Lsb0>`, and only the views are generic.
- `chunks`, `windows`, and the syntax `bits[2..10]`, for which `slice` stands. `BitArray`, `BitBox`, and the macros
  `bitvec!` and `bits!`. The other methods of `&mut BitSlice`, such as `swap`, `reverse` and the shifts.
- Loads and stores of types other than `u64`, and signed ones. Atomic and `Cell` words.
- `copy_from_bitslice` takes a view of any words and order, which is what the crate's `clone_from_bitslice` does; the
  crate's `copy_from_bitslice` takes only the same ones.
- The iterators: `iter_ones` and `iter_zeros` give a `Vec` here, and `iter`, `iter_mut`, `retain`, `drain` and
  `splice` are missing.
- The operators `&=`, `|=`, `^=` and `!`: the methods above do the same. `serde`, and atomic words for threads.

## Use it with an AI model

[`skills/bitvec-rattle`](skills/bitvec-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bitvec-rattle
/plugin install bitvec-rattle@bitvec-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bitvec-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep a map of free pages as a BitVec, and prove that allocating gives the lowest free page and marks only it.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bitvec/src`](bitvec/src) | The code, with its contracts |
| [`bitvec/specs`](bitvec/specs) | The definitions of the searches and the bit operations |
| [`bitvec/proofs`](bitvec/proofs) | The proofs |
| [`bit_vec`](bit_vec) | bit-vec-rattle's `BitVec`, which holds the bits, with its proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 93,600 cases, and compares each with what the Rust crate 1.1.1 gave. 80,800 are on
`BitVec<usize, Lsb0>`, `from_vec` and `into_vec`. They are 400 rounds, and each round acts 200 times at random on two vectors, `a` and `b`, with
every method above. The vectors grow past a few hundred bits, so the words fill and the bits cross from one word to the
next. A third of the rounds keep mostly to ones and a third to zeros, so that the searches find their bit late or not
at all, and `b` is often shorter or longer than `a` for the bit operations.

The other 12,800 are on views of memory: 400 rounds, each with up to six words of one of `u8`, `u16`, `u32` and `u64`
in `Lsb0` or `Msb0`, and 30 operations on random ranges of their bits. They read a view, load it, compare it with a view
of bytes, and write through `view_bits_mut` with `set`, `fill`, `copy_from_bitslice` from a view that starts elsewhere
in its word, `store_le` and `store_be`, then compare all the bits of the memory. Since the crate leaves the bits past
the end of a vector unspecified, `into_vec` is compared after its `set_uninitialized(false)`; here they are 0.

<details>
<summary><b>Twenty-eight planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in reading and writing one bit:
  - `get` reads the next bit
  - `replace` gives the new bit and not the old one
  - `swap` writes one of the bits twice
- in the searches:
  - `first_one` and the other first searches skip bit 0
  - `last_one` and the other last searches give one past the bit
  - `trailing_ones` counts one more
- in the counts: `count_zeros` counts the ones, and `some` forgets that not all bits may be 1
- in the bit operations:
  - `&=` is `|`
  - `^=` ignores the other vector
  - `|=` stops one bit early
- in the shifts: `shift_start` forgets the zeros it adds, and `rotate_right` turns by the wrong count

- in the views and the word operations, planted later:
  - `as_bitslice` starts at bit 1
  - `split_at` gives the back view the whole length
  - `first_one` and `first_zero` skip the words of the other kind
  - `load_le` and `load_be` triple the power of each bit
  - `BitSlice::count_ones` counts each one twice

- in the words, the orders and the mutable views, planted last:
  - `Msb0` gives the place of `Lsb0`, and says that the first bit of a piece is its lowest
  - `mirror` forgets the last bit of a piece, `source` ignores whether it loads big-endian, and `target` swaps the two
  - `view_bits_mut` starts at bit 1, and `BitSliceMut::slice` starts at `to`
  - `set` writes the other bit
  - `into_vec` gives no words
  - `first` always says `None`, a bug that always gives the answer for "nothing"

Each was refused because a contract was no longer proved, or a proof failed at values that the log shows. Four more in
the views were refused too, where the log shows only that a proof no longer fitted: `BitSlice` reads each bit
inverted, `slice` keeps the old start, `eq` says yes for two lengths, and `&=` pads the other vector with ones. So
were six in the new views: `with_digit` of `u16` clears the other digits, `load` reads as if the view started a word,
`fill` writes the other bit, `store_be` stores as `store_le`, `copy_from_bitslice` copies the first bit everywhere, and
`get` always says `None`; their logs show a hand proof that no longer fits, so they aren't counted either.
One more was refused too: `resize` that grows by one bit less, where a proof no longer fitted, but the log shows no value that breaks it. None of these eleven is counted. `push`, `pop`,
`insert` and `remove` are bit-vec-rattle's, whose own planted bugs are listed there. The sources without the bugs build
again.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `bitvec` 1.1.1 on `BitVec<usize, Lsb0>`, compiled by rustc 1.97 with LTO.
Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `push`, one bit into a new vector, up to 4096 | **1.97 ns** | 7.87 ns | 7.09 ns |
| `get`, one bit of 4096 | 5.17 ns | **2.53 ns** | 3.38 ns |
| `count_ones` of 4096 bits | 33.2 ns | 63.7 ns | **27.1 ns** |
| `first_one` of 4096 bits, whose one 1 is last | 227 ns | 60.6 ns | **55.0 ns** |
| `bitand_assign` of two vectors of 4096 bits | **40.0 ns** | 1,080 ns | 1,061 ns |

These are the best of three runs of 15 rounds each, on a shared cloud machine (Intel Xeon at 2.2 GHz) that others were
using at the time, so small differences mean little. `push`, `count_ones` and `bitand_assign` work on words.
`first_one` passes over the zero words, then reads the last word one bit at a time. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `bitvec` there.

### Why `bitand_assign` and not `&=`?

The methods are what the crate's operators call, and a contract on a method is easier to read. The operators may come.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //bitvec:bitvec.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/bitvec-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

bitvec-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`bitvec`](https://github.com/ferrilab/bitvec) by Alexander Payne (myrrlyn) and others, which is
under the [MIT](licenses/bitvec/LICENSE) license. It has no part in this port. The `BitVec` that holds the bits comes
from bit-vec-rattle. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
