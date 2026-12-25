# Proof-tool trial, Lean side: Aeneas (with Charon) and Lean 4 with Mathlib

2026-12-24. Everything here was measured on this machine (4 cores, 15 GB) unless it is marked as an estimate.

## Result

| | Translated | Proved | Rust lines | Statement lines | Proof lines | Planted fault |
|---|---|---|---|---|---|---|
| S1 `round_shr` | unchanged | yes, with one added fact about Rust's slices (below) | 38 | 8 | 304 | caught |
| S2 `rad_mul` | unchanged | yes | 10 | 6 | 45 | caught |
| S3 `exp_series` | unchanged | yes, against Mathlib's `Real.exp` | 14 | 4 | 114 | caught |
| S4a `mul_basecase_into` | unchanged | yes | 25 | 2 | 198 | caught |
| S4b `karatsuba::mul_into` | **not accepted as it stands** | not asked | | | | |

- Lines leave out blanks and comments. Proof lines count the whole file, its imports included. S1 and S4a also share
  `trial/Trial/Val.lean`: 1 line of specification (what a slice of words is worth) and 64 of proof.
- No Rust was changed for S1 to S4a. `check.sh` compares our copies with the originals.
- "Proved" means total correctness: for every allowed input the translated function returns (no panic, no overflow, no
  endless loop) and the result has the stated property.

**The added fact in S1.** The theorem has one hypothesis that the sample does not list: `8 * m.length ≤ Isize.max`.
Rust guarantees it for every slice (at most `isize::MAX` bytes), so it excludes no real call. The tool's model of a slice
only knows `length ≤ usize::MAX`. Under that model alone, `i + words + 1` could overflow for a slice of nearly
`usize::MAX` words. That last sentence is my reading of the code; I did not prove it in Lean. S4a needs no such
hypothesis.

## The final theorems, copied from the files

`f x ⦃ r => P ⦄` says: `f x` returns normally, and its result `r` satisfies `P`. A function that changes `out: &mut [u64]`
returns the new contents of `out`.

```lean
/-- `val w = Σ w[i]·2^(64·i)`. -/
def val (w : Slice U64) : ℕ := ∑ i ∈ Finset.range w.length, (w.val[i]!).val * 2^(64*i)

-- trial/Trial/RoundShr.lean
theorem round_shr_spec (out m : Slice U64) (k : Usize)
    (hlen : out.length = m.length) (hm : 1 ≤ m.length) (hk : k.val < 64 * m.length)
    (hslice : 8 * m.length ≤ Isize.max) :
    samples.round_shr out m k ⦃ r =>
      r.length = m.length ∧
      |(val r : ℝ) * 2^k.val - (val m : ℝ)| ≤ 2^k.val / 2 ∧
      (|(val r : ℝ) * 2^k.val - (val m : ℝ)| = 2^k.val / 2 → Even (val r)) ∧
      (2^k.val ∣ val m → val r * 2^k.val = val m) ⦄ := by

-- trial/Trial/RadMul.lean
theorem rad_mul_spec (a b : U32)
    (ha : 2^29 ≤ a.val ∧ a.val < 2^30) (hb : 2^29 ≤ b.val ∧ b.val < 2^30) :
    samples.rad_mul a b ⦃ (r, e) =>
      (2^29 ≤ r.val ∧ r.val < 2^30) ∧
      (a.val : ℝ) * (b.val : ℝ) ≤ (r.val : ℝ) * 2^e.val ∧
      (r.val : ℝ) * 2^e.val ≤ (a.val : ℝ) * (b.val : ℝ) + (a.val : ℝ) * (b.val : ℝ) / 2^29 ⦄ := by

-- trial/Trial/ExpSeries.lean
theorem exp_series_spec (x : U64) (hx : x.val < 2^56) :
    samples.exp_series x ⦃ r =>
      0 ≤ (Real.exp ((x.val : ℝ) / 2^64) - 1) * 2^64 - (r.val : ℝ) ∧
      (Real.exp ((x.val : ℝ) / 2^64) - 1) * 2^64 - (r.val : ℝ) < 8 ⦄ := by

-- trial/Trial/MulBasecase.lean
theorem mul_basecase_into_spec (out a b : Slice U64) (h : out.length = a.length + b.length) :
    nat.mul.mul_basecase_into out a b ⦃ r => r.length = out.length ∧ val r = val a * val b ⦄ := by
```

## Assumptions, as Lean prints them (`axioms.txt`)

```
'RoundShr.round_shr_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
'RadMul.rad_mul_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
'ExpSeries.exp_series_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
'MulBasecase.mul_basecase_into_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
```

These are Lean's three standard axioms, which Mathlib uses everywhere. There is no `sorry`, no axiom of ours and none of
Aeneas's. Aeneas's library does contain a few axioms (`get_unchecked`, atomics, `Pin`); no theorem here uses them.

## What must be trusted

1. **Charon and Aeneas**, the translators. They are ordinary programs without a machine-checked proof. The compiler that
   builds the shipped binary is trusted too, and Charon reads the code through its own nightly compiler.
2. **Aeneas's hand-written models of Rust's own functions.** They are definitions, so they do **not** show up in the axiom
   list. Used here: machine integers with checked `+ - * /`, shifts, casts, `u128::from`, `overflowing_add`,
   `slice::fill`, `iter().enumerate()`, `0..n`, `&mut out[i..j]`, reading and writing a slice.
3. **Lean's kernel.** `check.sh` also replays every module with `leanchecker`, a separate program on the same kernel.
4. **The statements above**, by reading them.

As a test of points 1 and 2, `check.sh` runs the compiled Rust and the translated functions on 5,536 inputs (S1, S2,
S3) and compares the results: all agree. S4a is not in that test, because its module is private to the crate.

The proofs cover 64-bit digits (`limb32` off), and hold for `usize` of 32 or 64 bits.

## Planted faults (`faults.sh`, output in `faults/`)

Every fault was translated, the proof then failed, and the code was put back. `trial/Witness.lean` also runs the
faulty translation on one input and shows that the statement itself is false there, so the failure is not only the
proof script tripping over changed code.

| | Change | Where the proof stops | On one input |
|---|---|---|---|
| S1 | `half == 1 && low != 0` | the rounding decision (`RoundShr.lean:320`) | 3/2 gives 1, an odd result for a tie |
| S2 | `p >> s` | the lower bound `a·b ≤ r·2^e` (`RadMul.lean:35, 40`) | `a = b = 2^29 + 1`: below the product |
| S3 | `k <= 3` | the loop ends at 4 and not at 8 (`ExpSeries.lean:104`) | `x = 2^56 − 1`: more than 8 units off |
| S4a | last carry not stored | the proof script no longer fits the code (`MulBasecase.lean:137`) | `(2^64 − 1)²` gives 1 |
| S4a, second | `0` stored in place of the carry | the value of that word (`MulBasecase.lean:158`) | the same |

**A failing proof does not always mean a wrong program.** The scripts follow the shape of the code, so a harmless
rewrite can also break them and needs a repair.

## S4b: Karatsuba (`s4b.sh`, output in `s4b/`)

Charon accepts all of it. Aeneas does not:

1. **Unchanged, with everything it calls:** Aeneas crashes (`Unreachable`) and writes no file. Karatsuba calls the
   dispatcher `mul::mul_into`, which reaches Toom-3, Toom-4 and the number-theoretic transform. Errors are reported in
   `karatsuba.rs`, `toom.rs`, `toom4.rs`, `ntt.rs`, `tft.rs`, `mul.rs` and `mod.rs`: nested borrows, closures that hold
   borrows, `core::ptr::eq`, and several internal errors of the tool.
2. **Unchanged, with the dispatcher left out** (Charon's `--opaque`, no change to the Rust): `mul_into` itself is
   translated, but `sub_in_place` is not ("Internal error, please file an issue"). In small tests the error appeared for
   `iter_mut().enumerate()` with a `break` when `borrow` is also used after the loop. `abs_diff_into` is translated, but
   Lean rejects the result: this version's library does not fit `iter_mut().enumerate()`.
3. **With those two loops written by index** (`s4b/indexed.diff`, 5 lines, the style `add_in_place` already has) and the
   dispatcher left out: Aeneas reports no error and Lean accepts the file. It holds three axioms: the dispatcher, and
   `Option::copied` and `Ordering::eq`, for which the library has no model. We would have to write those two.

## Cost of checking

- `check.sh` from clean: **65 s, peak 4.7 GB** (summed over all processes; 4.0 GB with shared pages counted once). About
  3 s translate, 5 s are the test against the compiled Rust, 29 s check the proofs and 26 s replay them.
  Building one proof file takes 3 to 6 s.
- Replaying all modules in one call went over 7 GB and the system killed a process for lack of memory, so `check.sh` does
  one at a time. The other agent shared the machine at that time (between 13:01 and 13:09 UTC), so its work may have been hit too.
- To download: Lean 608 MB, Aeneas with Charon and its Lean library 160 MB, Mathlib ready-built 459 MB, **1.2 GB in all**
  (figures given to me with the task), plus Charon's Rust nightly, whose download I did not measure.
- On disk: Lean 3.1 GB, Mathlib and its packages 7.4 GB, Aeneas 0.6 GB, the Rust nightly 2.2 GB.
- Work: by the file times, all four proofs were written in about ten minutes of an AI agent's time.

## Versions

Lean 4.36.0 (611c117b), Mathlib v4.36.0 (fc4f59e5), Aeneas nightly-2026.12.24-e70d34e, Charon 0.1.343 (bea3fcc2), Rust
nightly-2026-11-25 for Charon. The other Lean packages are pinned in `trial/lake-manifest.json`. The bigint copy is from
repository commit 5a86fd25.

## Licences

Aeneas, Mathlib and the Lean packages under it: Apache-2.0, except the package `Cli`, which is MIT. Lean ships its own
`LICENSE` and a `LICENSES` file for what it bundles; I did not go through those, nor Charon's, which does not come with
the release files here.

## What was hard

- **Little.** `step` runs through the translated code and proves most overflow conditions by itself. The arithmetic
  (joining shifted words, the rounding cases, the error of each series term) is ordinary Lean.
- **`if` in the middle of a function** stops `step*`. Each one needs a stated intermediate fact.
- **Large powers** such as `2^(64·n)` make some tactics hit the recursion limit. The files raise it, and a few steps use
  plain `omega` or a generalized variable.
- **Names move.** Three names I used from memory were already deprecated in this version (`if_true`, `if_pos`,
  `Mathlib.Data.Real.Basic`). I cannot say from one day how often an update breaks a proof.
- **The tool's guide** still recommends recursive loops (`-loops-to-rec`); the default form worked well here.

**What it forces on the Rust:** nothing for S1 to S4a. For new code: loops by index or over `iter()`, not
`iter_mut().enumerate()`; no `core::ptr::eq`, no closures that hold borrows, no `return` inside nested loops.

## Estimates

**(a) Karatsuba.** Feasible with the two loops rewritten, or once the tool is fixed. The dispatcher is the real question:
either its contract is a hypothesis of the theorem, or the fast tiers below it must be translated too, and many are not
accepted today. With the contract as a hypothesis I expect 500 to 900 lines of proof: compare, subtract, absolute
difference, add, trim, and the splitting of `out` and `scratch`. This is a guess from S4a's eight lines per line of Rust.

**(b) A function like exp at any precision.** The analysis carries over: S3 rests on `Real.exp_bound'`, which holds for any
number of terms, and the bound of one round is proved for any round. New work is the same argument over slices of words
in place of one word, choosing the number of terms from the precision, and the reduction of the argument, which needs
proved bounds of ln 2 at any precision. I expect this to cost several times S3 and S4a together. Nothing in this trial
tested it.

**A correction to the specification (§3).** It says Mathlib has no ready tactic for bounds of exp. Mathlib 4.36.0 has one,
`dyadic_interval`, for `exp` (I found nothing for sin or log in its folder). I tried it three times: it proved
`exp 1 < 2.7182818286` and `exp x < 1.004` for `0 ≤ x ≤ 0.00390625`, with the three standard axioms only. It did not prove
`exp x − (1 + x + x²/2) < 10⁻⁷` on the same range, tried once and without splitting the range. So it fits constants and
plain ranges, and the error of a series still needs a hand proof as in S3. The S3 proof does not use it.

## Files

- `check.sh`: the full check. `check.log`: its last run. `axioms.txt`: the assumptions.
- `faults.sh`, `faults/`: planted faults. `s4b.sh`, `s4b/`: Karatsuba.
- `rust/samples`, `rust/bigint`: unchanged copies. `rust/conform`: prints the test cases.
- `trial/Gen`: the translation (written by `check.sh`). `trial/Trial`: our proofs.
- `measure.py`: time and memory.

## What is NOT proved

- S4b, Karatsuba: nothing, as agreed. It is not accepted unchanged.
- The step from Rust to Lean, and the models of Rust's own functions: trusted, and only tested for S1 to S3.
- S1's hypothesis about the size of a slice: taken from Rust's rules, not proved.
- `mul_basecase_into` with 32-bit digits, and every other function of the crate.
- Speed and constant-time behaviour: not looked at.
