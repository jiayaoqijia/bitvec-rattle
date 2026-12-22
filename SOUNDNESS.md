# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every method gives the bits and the result that its contract says.** A `BitVec` is the list of its bits, the first
at index 0. The contracts are in [`bitvec/src`](bitvec/src), and the words that they use are in
[`bitvec/specs/Lib.antt`](bitvec/specs/Lib.antt) and in `bit_vec/specs`.

**The searches find the first or the last such bit.** `first_one` gives the least index whose bit is 1, below the
length, or `None` if there is none; `last_one` the greatest; and the others are alike. `leading_ones` and the like
count the bits up to the first that differs.

**The bit operations act index by index.** The result has the length of `self`. Past the end of `other`, its bits
count as 0, as in the crate.

**A view is the list of the bits of its words.** Bit `k` of the memory is digit `place width (k % width)` of word
`k / width`, where `place` is the order's: `i` for `Lsb0`, `width - 1 - i` for `Msb0`. Each word type proves that
reading and writing one digit does what its `digit_of` says, and each order proves its law: no two bits of a word are
one digit.

**A write through a mutable view changes the bits of the view, and no other bit of the memory.** The contract of
`set`, `fill`, `copy_from_bitslice`, `store_le` and `store_be` states the list of all the bits of the words afterwards.
It also says that the view's start and length, the number of words and what they will hold at the end of the loan
stay the same.

**`load` and `store` follow the crate's `BitField`**, as `specs.source` and `specs.target` define it: by the pieces in
which the words cut the view. That this definition is the crate's is tested, and so is that `target` undoes `source`.

**`==` and `cmp` are those of lists of bits**, and they have the laws of an equivalence and of a total order.

**They never panic, except where a contract says so, and always end.** An index or a count past the end panics, as in
the crate; so does a push onto `usize::MAX` bits.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Are the answers those of `bitvec`? | The tests compare them in many cases, on `BitVec<usize, Lsb0>` and on views of `u8` to `u64` words in both orders |
| Does `store` then `load` give the number back? | The tests, in each order and word type; the proofs give only both directions by their definitions |
| Is `capacity` the crate's? | No. Its contract says only that it is at least the length |
| Can a program run out of memory or stack? | Nothing. That ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts**, and the words that they use: those of `bitvec/specs` and `bit_vec/specs`, and lists, `take`,
  `drop`, `set` and `replicate` of Rattle's library. A proof shows that the code does what they say, not that they say
  what you want.
- **bit-vec-rattle**, whose `BitVec` holds the bits. Its proofs are checked with each build here.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
