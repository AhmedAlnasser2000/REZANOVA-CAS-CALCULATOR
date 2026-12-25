# Frozen reference data for rezanova-primes (generated 2026-12-24)

Owner's rule (2026-12-24): outside tools enter tests only as frozen data generated once; they never run in automation.
Generated in the primes study's cloud session from PARI/GP 2.19.1, FLINT (development head 63e7638, 2026-12-23) and primecount 9.1. Every set is cross-checked by an independent tool or algorithm.

## The machine-word sets (PRIMES1)

Generator: `words.gp` (PARI/GP 2.19.1, `default(factor_proven, 1)`, so every factor in these files is proved). Cross-check: `xcheck.c` against FLINT's `fmpz_is_prime` and `fmpz_factor`. The generator scripts (`words.gp`, `xcheck.c`, `spsp2.c`) are held by the owner with their provenance, not in git.

| File | Rows | Seed | Content | FLINT cross-check |
|---|---|---|---|---|
| `u64-random.tsv` | 5,000 | 202612241 | odd n in [2^63, 2^64), isprime, factorization | 0 disagreements |
| `u64-semiprimes.tsv` | 5,000 | 202612242 | n = p·q, p ≤ q primes in [2^31, 2^32) | 0 |
| `u64-small-random.tsv` | 5,000 | 202612243 | n in [2, 2^40] | 0 |
| `u64-boundary.tsv` | 3,007 | — | 2^k + j, k ∈ {16, 31, 32, 47, 48, 62, 63, 64}, −200 ≤ j ≤ 200, 2 ≤ n < 2^64 | 0 |
| `u128-random.tsv` | 1,000 | 202612244 | odd n in [2^127, 2^128) | 0 |
| `u128-semiprimes.tsv` | 1,000 | 202612245 | p, q primes in [2^63, 2^64) | 0 |
| `u96-semiprimes.tsv` | 1,000 | 202612246 | p, q primes in [2^47, 2^48) | 0 |
| `u128-boundary.tsv` | 1,206 | — | 2^k + j, k ∈ {64, 80, 81, 82, 96, 127, 128}, −100 ≤ j ≤ 100, 2^64 ≤ n < 2^128 | 0 |
| `spsp2-below-2^32.txt` | 2,314 | — | every base-2 strong pseudoprime below 2^32 (`spsp2.c`: base-2 strong test plus the deterministic bases 7 and 61) | each row confirmed by PARI as a composite base-2 strong pseudoprime; the count equals the 2,314 that FLINT's documentation states |

Row format: `n<TAB>isprime<TAB>p1^e1*p2*…` (factors ascending, exponent shown only when above 1); semiprimes: `n<TAB>p<TAB>q`.

## PRIMES2 (big): integers of any size (`big/`, generated 2026-12-25)

Generated from PARI/GP **2.15.4** (the version installed here; the PRIMES2 plan names 2.19.1). The generator scripts (`lib.gp`, `bpsw.gp`, `special.gp`, `other.gp`, `run.sh`) are kept with the owner's working files (`.task_tmp/primes2-frozen/gen/`), not in git. Decimal, tab-separated, one row per line.

Commands, run from the generator directory, with `run.sh SCRIPT ASSIGNMENTS` = `echo "ASSIGNMENTS read(\"SCRIPT\")" | gp -q -f --default parisizemax=1000000000 --default threadsizemax=128000000`:

```sh
for D in 150 300 600 1000; do sh run.sh bpsw.gp "D=$D; OUT=\"../out/bpsw-$D.tsv\";"; done
sh run.sh special.gp ""
sh run.sh other.gp ""
sh run.sh verify.gp ""
```

`threadsizemax` is needed because a parallel `isprime` at 1,000 digits can overflow PARI's default thread stack.

Time rule: every `isprime`, `primecert` and `primecertisvalid` call on a large number is under `alarm(110, …)`. PARI's proofs draw from the same random generator as the number search, so a rerun gives the same numbers only where the same proofs finish within the limit.

| File | Rows | Seed (`setrand`) | Content |
|---|---|---|---|
| `bpsw-150.tsv`, `bpsw-300.tsv`, `bpsw-600.tsv`, `bpsw-1000.tsv` | 150 each | 202612250000 + digits | `n`, kind, `ispseudoprime`, `isprime`. Per file: 50 `random` (odd), 35 `prime`, 25 `semiprime` (15 balanced, 5 with a 20-digit factor, 5 p(2p−1)), 20 `carmichael` (Chernick (6k+1)(12k+1)(18k+1), factors BPSW-tested and proved), 20 `spsp2` (each passing a base-2 strong test: p(cp−c+1) for c = 2, 3, 5, Chernick numbers, and at 600 and 1,000 digits, one Mersenne composite each (2^1993−1 in bpsw-600 row 131, 2^3319−1 in bpsw-1000 row 131)) |
| `special.tsv` | 26 | 202612250001 | `n`, form, PARI's N−1 certificate (`primecert(n,1)`, accepted by `primecertisvalid`) or `-`: 9 k·2^n+1, 2 k·2^n+1 with large k, 9 k·2^n−1, 5 2·∏(primes)·j+1, 1 random 70-digit prime |
| `coverage.tsv` | 200 | 202612250002 | 50 random primes each of 40, 60, 80 and 100 digits (`isprime` = 1) |
| `kronecker.tsv` | 2,000 | 202612250003 | a, n, `kronecker(a,n)`, a and n in [−10^40, 10^40] |
| `pari-n1.txt` | 33 | 202612250004 | N−1 certificates accepted by `primecertisvalid`: three random primes each of 20–100 digits, then 3·2^189+1, 5·2^127+1, 13·2^316+1 |
| `pari-forgeries.txt` | 3 | — | composite "certificates" that `primecertisvalid` wrongly accepts |

Cross-checks:
- `isprime` = 1 in `bpsw-*` means `isprime`, `primecert` (ECPP) and `primecertisvalid` all succeeded. `isprime` = 0 is PARI's verdict on a composite. `-` means not proved.
- At 1,000 digits only the first 5 `prime` rows were put to proof (each takes minutes); every other BPSW-positive row has `-`.
- The k·2^n−1 rows with no certificate were proved by a Lucas–Lehmer–Riesel test written in `special.gp`. A certificate is `-` when PARI did not finish one within the time limit (N−1 too hard to factor).
- Strong base-2 tests use the script's own `sprp2`: `ispseudoprime(n, k)` with k ≥ 1 uses random bases.
- **Hand-copied values in the tests** (PARI 2.15.4): `big_prime.rs` has `nextprime(2^130)` = 1361129467683753853853498429727072845993. `interop_pari.rs` has N = 15141·2^60+1 = 17456384501252270063617 = 73975084243·235976541019 (`isprime` = 0), for which `primecertisvalid([N, [2, 3, 7, 103]])`, with all of N−1 listed, is 1.
- **Forgeries:** `[15,[2,7]]`, `[4,[3]]` and `[341,[2,5,17]]` each give `primecertisvalid` = 1 on 2.15.4 (confirmed by the generator, with `isprime(N)` = 0), as they did on 2.19.1 in the earlier study.

### PARI exports (`pari-exports.tsv`, PRIMES2 Task 11)

Our own export, frozen: `Certificate::to_pari` of hand-built certificates of `special.tsv`'s eleven k·2^n+1 rows (lines 1–9 with all of N−1 factored; lines 10 and 11 with PARI's part of it, as `bls-cube` with m = 1), and PARI **2.15.4**'s verdicts on each. Rows: `n<TAB>our text<TAB>primecertisvalid<TAB>isprime`; every verdict is 1.

**What `primecertisvalid`'s 1 is worth.** For a bare prime of the list, PARI 2.15.4's `primecertisvalid` appears to check no pseudoprime condition: it accepts essentially any composite of this shape. It accepted 2,719 of 2,719 random composites (2k+1)·2^20+1 given as `[N,[2]]`, and 964 of 964 composites k·2^60+1 with all of N−1 listed (the Task 11 review; a smaller rerun gave 200 of 200 and 100 of 100). It does apply the bound F > N^(1/3) and the square test, and it checks the witness inside a triple. All eleven exports list bare primes only, so their `primecertisvalid` = 1 confirms format, divisibility, size and the square test, not the witnesses or primality. The `isprime` column is PARI's own proof that each N is prime; that our witnesses are right is `check`'s verdict alone.

Generated once by `pari-exports.sh` (in `.task_tmp/primes2-frozen/gen/`, not in git), run from the repository root: it appends a printing test (`pari-exports.rs.snippet`) to `tests/interop_pari.rs` for one run, restores the file, and asks each text of gp:

```sh
echo "v = alarm(110, primecertisvalid($text)); print(if(type(v) == \"t_INT\", v, \"timeout\")); quit" | gp -q -f --default parisizemax=1000000000
echo "v = alarm(110, isprime($n)); print(if(type(v) == \"t_INT\", v, \"timeout\")); quit" | gp -q -f --default parisizemax=1000000000
```

The nested-triple text pinned in `interop_pari.rs` (`pari_export_pratt`, N = 811656739243220271677) was checked the same way, with `primecertisvalid` = 1 and `isprime` = 1.

**Hand-built primes in `big_prove.rs`** (Task 10, found with PARI/GP 2.15.4 and kept as constants; each test checks the number's shape, and `check` proves it prime):
- `RECURSIVE` = 2·234·q + 1, q = 2^128 + 51: with `sm(x)` the part of x below 2^16 (repeated gcds with the product of the primes below 2^16), the first k in `for(k=1,5000, N=2*k*q+1; if(isprime(N) && (N+1)/sm(N+1) > q, ...))`, so that N − 1 is split first and needs q's own certificate.
- `FEASIBLE` = 5444517870735015415419091642112415269341: N ≡ 1 (mod F₁ = 4·3·5·7·11·13·17), N ≡ −1 (mod F₂ = 2·19·23·29·31·37), (N − 1)/F₁ and (N + 1)/F₂ coprime to every prime below 2^16, lcm(F₁, F₂)³ < N, and Theorem 20 holding with B₁ = B₂ = 2^16 at the smallest m (5755): the first such prime in that progression from j₀ = ⌊(2^132 − N₀)/lcm⌋ + `random(10^6)` after `setrand(202612250010)`, N₀ the progression's least element.

**Golden `prove_big` primes** (`rezanova-primes-check/golden/cases.txt`, PRIMES2 Task 13; found once with PARI/GP 2.15.4, kept as case inputs; `check` proves each certificate).
- Twelve primes of 150 to 264 digits, the first hit of each search from the stated start (`ispseudoprime`, `default(factor_proven, 0)`):
  - k·2^e + s, odd k upwards from k₀ (`nextk(e,s,k0)`), for (e, s, k₀) = (500, 1, 3), (600, 1, 11), (700, 1, 101), (800, 1, 7), (500, −1, 5), (610, −1, 13), (690, −1, 101), (820, −1, 9);
  - 2·B#·j + 1, B# the product of the primes up to B, j upwards from 1, for B = 367, 431, 521, 631.

  ```gp
  nextk(e,s,k0)={my(k=k0); while(!ispseudoprime(k*2^e+s), k+=2); k*2^e+s}
  prp(B)={my(P=vecprod(primes([2,B])), j=1); while(!ispseudoprime(2*P*j+1), j++); 2*P*j+1}
  ```

- Seven primes, one for each step form the prover ends in (`bls-cube` and `bls-cube-plus` with and without a bound, `bls-combined`, `morrison` and `pocklington` with a bound), picked from 1,840 random primes of 130 to 400 bits as the one of its form that our prover proved fastest:

  ```gp
  setrand(202612250013);
  forstep(bits=130,400,6, for(i=1,40, p=nextprime(2^(bits-1)+random(2^(bits-1))); print(p)));
  ```

  The eighth such line is `big_prove.rs`'s `FEASIBLE` (above), a `bls-combined` step with m = 5755.
