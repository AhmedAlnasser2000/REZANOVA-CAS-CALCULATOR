# Rocq side of the proof-tool trial

2026-12-24. Everything is in `<trials>/rocq`. Numbers marked *estimate* are judgement. All others were measured.

## 1. Result

- **S1, S2, S3 and S4a are proved** in Rocq, for all allowed inputs, about the **unchanged** Rust, with no holes and no axiom of ours. S1 needs one extra condition that is true of every Rust slice (§4).
- **They are not proved with hax.** hax builds and runs, but its Rocq output cannot be used for any of the samples (§2). As the instructions allow, **Aeneas's own Rocq output took its place, for all four.** So this is a result for "Aeneas with Rocq", not for "hax with Rocq".
- **S4b (Karatsuba):** hax stops on it. Aeneas crashes on the full call graph, but translates all of Karatsuba's own code except one helper (§7).
- Aeneas's Rocq side is much less finished than the translator itself. Its library lacks definitions its own output needs, and some of its models of Rust are wrong. We had to supply and correct these, and they must be trusted (§3, §6).

| | Rust changed | Proved | Rust lines | Statement and definition lines | Proof lines | Planted fault |
|---|---|---|---|---|---|---|
| S1 `round_shr` | no | yes, with the slice-size condition | 38 | 53 | 228 | rejected, and shown false |
| S2 `rad_mul` | no | yes | 10 | 22 | 48 | rejected, and shown false |
| S3 `exp_series` | no | yes | 14 | 37 | 120 | rejected, and shown false |
| S4a `mul_basecase_into` + 2 callees | no | yes | 25 | 41 | 172 | rejected, and shown false |
| shared by all (`Common.v`) | | | | 101 | 168 | |
| our definitions of Rust functions | | | | 129 lines added and 23 removed in `Primitives.v`, 99 in the three `*External.v` files | | |

Lines are non-empty and without comments. The first `Primitives.v` figure counts comments too. S3 includes 5 lines for a second version of one bound that the theorem does not use.

## 2. hax

**Building it worked, in about 8 minutes at 3 cores,** and no site was blocked.
- Rust parts: `build-hax-rust.sh`, 6 min, with hax's own nightly 2025-11-08. The name extractor calls the new `cargo-hax`, so that must already be on the path.
- OCaml engine: `build-hax-engine.sh`, 2 min. We used nixpkgs' OCaml 5.5.2, whose packages are ready-built. hax asks for 5.4.1, which would have meant compiling about 40 packages.
- One change to hax: `non_empty_list` was removed from two build files. It is not in nixpkgs and no source file uses it (`patches/hax-engine-build.patch`).
- hax's Rocq library compiles with Rocq 9.3.1 in 10 s.

**What stopped it** (evidence in `hax-record/`):

| Sample | Unchanged | After the smallest change to the Rust |
|---|---|---|
| S2 | Text is produced, but Rocq rejects it: `f_mul was not found` | No change to the Rust can help |
| S3 | `while` is not implemented (hax issue 933) | With `for k in 2..8`: text, but Rocq reports a syntax error: `fun (s,t) _` lacks a quote mark. Its helper `mul_high`: `f_shr was not found` |
| S1 | the same, three times | With `for` loops: text, the same syntax error. Its helper `word`: `f_lt was not found` |
| S4a | `continue` is rejected | With `if m != 0 { … }`: text, the same syntax error |
| S4b | 294 errors over the call graph. In Karatsuba itself: `split_at_mut` and slices borrowed for writing | not tried |

The causes are in the tool, not in our Rust:
1. **The translation and hax's own library do not fit together.** The output says `f_add`, `f_mul`, `f_shr`; the library defines `Add_f_add` and so on. Functions such as `update_at_usize`, `fold_enumerated_slice` and `impl__len` are missing.
2. **Types of conversions are lost.** `mul_high` becomes `cast (f_shr (f_mul (cast a) (cast b)) 64)`. Nothing says that the product has 128 bits. With 64 bits the result would be wrong, so adding the missing library cannot repair this.
3. **Panics do not exist in the output.** Integers wrap silently, so "nothing overflows" and "never panics" cannot even be stated.
4. **`for` runs backwards in hax's library.** `for i in 0..4` visits 3, 2, 1, 0 (`hax-record/order.v`). For a loop with a carry this proves facts about a different program.

## 3. What was done with Aeneas

`translate.sh` runs Charon and Aeneas on the copies in `src/` and `src-bigint/`. Both are identical to the originals, and `check.sh` prints whether they still are. The translation is of the build with overflow checks and debug assertions on, so an overflow, a bad index, a bad shift, a division by zero or a failed `debug_assert!` is a failure value, and `= Ok …` in a theorem excludes all of them.

**Two mechanical edits of the output** (by `translate.sh`), because Rocq refuses the text as written:
- the pattern in a loop's state, `fun ((a, b) : T)`, gets the quote mark that Rocq needs;
- one trait instance (`slice::Iter`) is defined in terms of itself. The inner use, in a method nobody calls, points to a copy without that method. The script stops if it does not find exactly this one place.

**The library `coq/Primitives.v`** is Aeneas's own, with every change marked `TRIAL` (`patches/primitives.patch`):
- *Missing, added:* `loop`, `Cont`, `Done`, `u64::BITS`, `u128::from(u64)`.
- *Bare axioms with no properties, now definitions (13):* `|`, `&`, `<<`, `>>`; slice length, index, update; `&s[a..b]` and its relatives.
- *Wrong, corrected:* a narrowing `as` failed, where Rust keeps the low bits (S4a needs this); `x % 0` returned `x`, where Rust panics.
- *Wrong, but not used here and left alone:* signed division rounds down (−7/2 gives −4; Rust gives −3); `mem::replace` drops the new value. Shown in `aeneas-record/LibraryModels.v`.

`coq/ModelCheck.v` runs the translated functions inside Rocq on seven inputs. The results equal what the real Rust program printed.

## 4. The theorems

`Ok` means: no panic, and the loops end. `to_Z` is the number a machine integer stands for, `words` the list behind a slice, and `val` the sum Σ w[i]·2^(64·i).

```coq
Theorem rad_mul_correct (a b : u32) :
  2 ^ 29 <= to_Z a < 2 ^ 30 -> 2 ^ 29 <= to_Z b < 2 ^ 30 ->
  exists r e : u32, rad_mul a b = Ok (r, e) /\
    2 ^ 29 <= to_Z r < 2 ^ 30 /\
    (let product := (IZR (to_Z a) * IZR (to_Z b))%R in
     let result := (IZR (to_Z r) * powerRZ 2 (to_Z e))%R in
     product <= result <= product + product / 2 ^ 29)%R.

Theorem exp_series_correct (x : u64) :
  (to_Z x < 2 ^ 56)%Z ->
  exists s : u64, exp_series x = Ok s /\
    0 <= (exp (IZR (to_Z x) / 2 ^ 64) - 1) * 2 ^ 64 - IZR (to_Z s) < 8.

Definition rounds_to_nearest_even (r m k : Z) : Prop :=
  2 * Z.abs (r * 2 ^ k - m) <= 2 ^ k /\
  (2 * Z.abs (r * 2 ^ k - m) = 2 ^ k -> Z.even r = true) /\
  ((2 ^ k | m) -> r * 2 ^ k = m).

Definition fits_in_memory (w : slice u64) : Prop := 8 * Z.of_nat (length (words w)) <= usize_max.

Theorem round_shr_correct (out m : slice u64) (k : usize) :
  length (words out) = length (words m) ->
  (1 <= length (words m))%nat ->
  to_Z k < 64 * Z.of_nat (length (words m)) ->
  fits_in_memory m ->
  exists out' : slice u64, round_shr out m k = Ok out' /\
    length (words out') = length (words m) /\
    rounds_to_nearest_even (val (words out')) (val (words m)) (to_Z k).

Theorem mul_basecase_into_correct (out a b : slice u64) :
  length (words out) = (length (words a) + length (words b))%nat ->
  exists out' : slice u64, nat_mul_mul_basecase_into out a b = Ok out' /\
    length (words out') = length (words out) /\
    val (words out') = val (words a) * val (words b).
```

`exp` is the exponential of Rocq's standard library, defined there by its power series.

**The extra condition in S1.** `fits_in_memory` is not in the sample. Rust guarantees something stronger: no slice is larger than `isize::MAX` bytes. Aeneas's model leaves this out and allows `usize::MAX` *words*, and for such a slice `i + words + 1` in the code really would overflow. The condition could be moved into the model of slices instead.

## 5. Assumptions

Printed by Rocq (`Print Assumptions`), saved in `assumptions.txt`, and compared exactly on every run.

| Axiom | Whose | S1 | S2 | S3 | S4a |
|---|---|---|---|---|---|
| `usize_max`, `isize_min`, `isize_max` exist, and are at least as wide as 32 bits | Aeneas's library, about Rust's word size | x | x | x | x |
| `sig_forall_dec` | Rocq's real numbers | x | x | x | x |
| `functional_extensionality_dep` | Rocq's standard library | | x | x | |
| `sig_not_dec` | Rocq's real numbers | | | x | |

S1 and S4a use no real numbers. They need `sig_forall_dec` because we define `loop` with it.

CoqInterval proves S3's bound on the rest of the series in one line, but adds about 50 axioms on Rocq's 63-bit machine integers. We proved that bound by hand instead (35 lines) and kept the one-line version beside it.

## 6. What must be trusted

1. **Charon and Aeneas**, unverified: Rust compiler output to Rocq.
2. **Our definitions of Rust's functions:** the `TRIAL` parts of `Primitives.v`, and `Samples_FunsExternal.v`, `Basecase_TypesExternal.v`, `Basecase_FunsExternal.v` (`overflowing_add`, ranges, `iter().enumerate()`, `fill`). Tested on seven inputs, not proved.
3. The two edits in §3.
4. **Rocq's kernel.** `check.sh` also runs the independent checker `coqchk` on our files, but not on the installed libraries.
5. The axioms in §5, and that the theorems say what the samples ask.

**Only the 64-bit digit build is covered.** The WebAssembly build uses 32-bit digits. That is a different translation and needs its own proof, or one written for both widths.

## 7. Planted faults and Karatsuba

`faults.sh` plants each fault in a throwaway copy, translates again and runs `check.sh`. All four were rejected, in the proof about the changed code (`faults/*.log`). In those logs the proof *scripts* stop because the code has a new shape, which a harmless edit would cause too. So for each fault we also proved that **the promised statement is false** for one input (`faults/*.v`): S1 rounds 3/2 to 1; S2 is too low at a = b = 2^29+1; S3 is off by 8 units or more at x = 2^56−1; S4a loses the top digit of (2^64−1)². `check.sh` was also seen to reject an `Admitted`, a new axiom and a hidden one.

**Karatsuba with Aeneas** (`s4b-record/`):
- *Full call graph:* Aeneas crashes. Karatsuba calls the dispatcher, which calls Toom-3, Toom-4 and the number-theoretic transform. Before the crash it reports 15 functions it cannot translate, 12 of them in Toom and the transform, mostly for unsupported borrows.
- *Dispatcher left external:* everything translates except `sub_in_place` (internal error on `iter_mut().enumerate()` with `break`). Written with an index, it translates too.
- *Dispatcher included, Toom and transform external, with that one change:* everything translates, as one group of functions that call each other. We did not try to compile that text. Rocq normally refuses such recursion, so Aeneas's `-use-fuel` option would be needed.

## 8. Cost and versions

- **`check.sh`:** 27 to 29 s from a clean start; 30 to 33 s of CPU; the largest process used 704 MB.
- **Download for `check.sh`:** Rocq and libraries 546 MiB (2.2 GiB unpacked), much of it a graphical editor that comes with this package; Rust nightly about 280 MiB; Charon and Aeneas 79 MB unpacked. Gappa is in the shell but unused.
- **For hax as well:** about 310 MiB of OCaml packages and 270 MiB of Rust, and about 3 GB of build files (removed afterwards).

| | Version | Licence |
|---|---|---|
| Rocq / standard library | 9.3.1 / 9.2.0 | LGPL-2.1 |
| CoqInterval | 4.11.5 | CeCILL-C |
| Coquelicot, Flocq | 3.4.5, 4.2.2 | LGPL-3.0 |
| MathComp boot, Bignums | 2.6.0, 9.0.0 | CeCILL-B, LGPL |
| Gappa (unused) | 1.8.0 | CeCILL-2.1 / GPL-3.0 |
| Aeneas | nightly-2026.12.24, e70d34e | Apache-2.0 |
| Charon | 0.1.343, bea3fcc | not checked |
| Rust for Charon | nightly-2026-11-25 | |
| hax | 0.5.1, 9eb0656b | Apache-2.0 |
| coq-record-update (hax only) | 0.3.6 | none stated in nixpkgs |

`shell.nix` names a fixed nixpkgs release but no hash for it.

## 9. What was hard, and what to expect

- **The Rust needed no change.** The work went into the library, not the code. It would have to be extended for each new standard-library function we use, and kept up to date by us: Aeneas's own Rocq library trails its translator.
- **S1 was the longest proof** (three loops, bit tricks). S3's analysis was short: the loop loses less than 1.01 units per term.
- **Rocq's libraries helped less than expected.** CoqInterval was used for one optional line and one counterexample. Flocq and Gappa were not needed for whole-number code like this.
- **(a) Karatsuba** (*estimate*): 3 to 5 times S4a, once `sub_in_place` is settled. It needs definitions for roughly 15 more library functions. Its proof also rests on every tier the dispatcher can call, so those must be proved or named as assumptions.
- **(b) exp at any precision** (*estimate*): the real analysis carries over, with the number of terms as a variable instead of 7. The larger part is arithmetic on rows of words, where S1 and S4a are the pattern. CoqInterval cannot help when the precision is a variable.
- **Breakage between versions** was not measured.

## 10. Not proved

- Nothing with hax.
- Karatsuba.
- The 32-bit digit build.
- S1 for a slice larger than memory (`fits_in_memory`).
- That Charon, Aeneas and our definitions of Rust's functions are faithful to Rust.
