# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `bitvec`

Copyright (c) 2018 myrrlyn (Alexander Payne), under the [MIT](licenses/bitvec/LICENSE) license. Its source is at
[ferrilab/bitvec](https://github.com/ferrilab/bitvec).

| Files | Follow |
|:--|:--|
| `bitvec/src/lib.rt`, `traits.rt` | The interface of `BitVec` in version 1.1.1, in its `src/vec` and `src/slice`: the names, the signatures and what each method does |

The code inside is new. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is
in this repository.

## bit-vec-rattle

The folder `bit_vec` is the package of [bit-vec-rattle](https://github.com/jiayaoqijia/bit-vec-rattle) at commit
[`9dddc91`](https://github.com/jiayaoqijia/bit-vec-rattle/tree/9dddc912c58f7696be4bd6e4cf076cbaf9174313), with its
proofs, unchanged. It is by the same authors and under the same license as this repository. It follows the interface of
the Rust crate `bit-vec`, by the Rust Project Developers, under the [MIT](licenses/bit-vec/LICENSE-MIT) or
[Apache-2.0](licenses/bit-vec/LICENSE-APACHE) license, and parts of it began in
[fixedbitset-rattle](https://github.com/jiayaoqijia/fixedbitset-rattle), as its own THIRD_PARTY.md says.

`bitvec/proofs/Impls.antt`, the laws of `Eq` and `Ord`, is a copy of the file of that name in `bit_vec/proofs`, without
the law of hashing.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
