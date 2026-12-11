# G10 results — the fast paths and first figures

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## What exists now

The kernel computes what G8 and G9 made exact without big-integer fractions in the usual cases. No result changed: every pinned digest is G9's.

| Piece | What it does | Example |
| --- | --- | --- |
| An exact sum of products, rounded once (`kernel/round/sum.rs`) | `p·a + q` for short fractions and a double, exactly as one whole number of 128 bits over one of 64, rounded down and up by one division | `0.1·7 + 0.3` is the one double 1, though no double is 0.1 or 0.3 |
| The tightest enclosures of a form's ends (`Enclosure::tight_ends`) | one question of the interval interface; binary64 answers it by the sum of products, any other type from the exact ends | a line's value is the span of the two |
| Decisions from enclosures first (`base/exact.rs`) | a step, a comparison, a quotient and a remainder are decided from the enclosures of the exact ends; the fractions answer only where those do not tell | `floor(0.1·x + 0.3)` on a cell ending at 7 knows the end is exactly 1 |
| A remainder's tooth, guessed and checked | ordinary double arithmetic proposes the tooth; one exact rounding checks it and gives the remainder's ends | `mod(x, 0.1)` on a cell from 0.5: the guess 5 is checked by `x − 0.5` being in `[0, 0.1)` |
| What a value already says (`base/cell.rs`) | the opposite and the sign of a line are read from its value | `−x` and `|x|` compute no end again |
| Whole powers (`kernel/round/power.rs`) | the first round in machine words; big integers only where it does not decide | `x^7` on a cell that is not round: 193 ns where it took 1,029 |
| The walk and the call | lists of numbers, ranges, lengths and positions once per call; what a call fixes of a tape kept for the next call with the same slider values; one working memory for every cell and call | a view that moves under still sliders prepares nothing again |
| Short fractions (`base/rational/`) | sums and products of fractions whose parts fit 63 bits in machine arithmetic | `0 − 0.1·5` forms no big integer |

## Results

- **No result changed.** Rounding `6011a73f6869dad0`, intervals `eb28b4ed2db3de90`, tapes `ca6bf7881aa3bd28`, the corpus `dd1a3fa1ba122682` (3,987 calls) and the session's 37 answers, natively for both digit sizes and in both WebAssembly builds. A replay of three million rounds of each kind gives the same digests on G9's commit and on this code (`bc7301c1e9860113`, `a2a17bb4100e1f09`, `75871898a0c80e9c`), in 50 s where G9 took 138 s.
- **The fast route against fractions alone:** the same bits, claims and notes at every instruction of 150,000 generated tapes (600,000 evaluations), both digit sizes.
- **The sum of products against the exact rationals:** about 35 million comparisons on every value of the formats with 4, 5 and 6 bits, 600,000 on generated doubles, 600,000 cells for the ends given at once; none differs.
- **Planted faults:** 99 single faults in the new code; 97 make a test fail. Two change no result (the first round of a whole power then gives up or finds the right neighbours, and the long rounds answer). Two wrong guesses of a tooth, planted on purpose, change nothing.
- **The short run** (Node 24, five fresh processes per state; `docs/architecture/graphing/k1-g10-short-run.md`), nanoseconds per cell as one batch per call:

| Workload | Before G8 | After G9 | Now |
| --- | --- | --- | --- |
| implicit curves, round view | 313 | 834 | 299 |
| implicit curves, panned view | 693 | 1,437 | 350 |
| explicit curves at points | 166 | 707 | 175 |
| a curve with sliders | 591 | 1,170 | 191 |
| lists | 846 | 2,849 | 803 |
| a sweep of a slider | 588 | 1,015 | 198 |
| two levels of cells, shortened tapes | 493 | 1,085 | 468 |
| `0.5·x + 2` | 295 to 297 | 591 to 768 | 153 to 154 |
| `0.1·x + 0.3` | 304 to 305 | 756 to 967 | 177 to 180 |
| `mod(x, 0.1)` | 234 to 236 | 1,166 to 1,570 | 246 to 254 |
| `floor(0.1·x + 0.3)` | 328 to 330 | 1,552 to 2,031 | 329 to 330 |
| `x^3`, edges not round | 605 | 667 | 145 |
| `x^7`, edges not round | 1,029 | 1,097 | 193 |

- **The user's bar** (not slower than before G8 on any workload, within the spread): as one batch per call, met on 18 of 21 rows; **missed on `mod(x, 0.1)` on round edges** (254 against 236, 8%, ranges apart); two rows 5% above inside the spread (`mod(x, 0.1)` on edges that are not round; the explicit curves at points). As one call per cell, 10 of 17 rows at or below; four 2% to 8% above with ranges apart (the explicit curves 6%, `mod(x, 0.1)` on round edges 8%, `floor(0.1·x + 0.3)` on round edges 2%, `x^3` on round edges 5%), three above inside the spread.
- **How often a fast path gives up** (counted natively on the workloads): no line and no decision went to the fractions; the only ends not given at once were of values that exist nowhere (`√x` left of zero).
- **The product module:** 14 exports, no imports; plain 355,020 bytes, SIMD 353,704 (after G9: 340,506 and 338,725).

## Departures from the plan

- **The reciprocal computed once per call (Möller and Granlund 2011) is not built.** Measured natively, the two divisions of a line's ends are about 14 ns of its 50 ns; lines already take half of what they took before G8. Granlund and Montgomery (1994) was therefore not read and is not used. Recorded as a lead for K6.
- **Two stages and a checked guess, not three stages.** The fixed-size exact arithmetic is inside the first stage's enclosures; nothing on the workloads reached the fractions.
- **No float-only route:** the whole-number route is not the slower one.
- **Added:** what a value already says; what a call fixes kept from call to call; short fractions in machine arithmetic; lists and positions once per call.

## What was found on the way

- **The first measurement** showed the kernel after G9 at 2 to 6 times its time before G8 on everything but the powers.
- **The system profiler could not be used** (a system setting forbids it); the time was found by timing pieces natively and by trying changes.
- **An experiment that gained nothing and is out again:** 128-bit shifts written as 64-bit shifts for WebAssembly.
- **The planted faults found four gaps in my new tests** (a product too long for the fixed size; two numbers between the same two doubles; the length of the sum of two lists; notes in memory that is used again) **and a kind of fault no result shows:** a fast path that stops answering. The counting test written for that found two usual cases that still went to the fractions: a cell's edge exactly on a tooth of `mod(x, 0.1)` (and every negative divisor's guess), and `0.1·x` against 0.3 at `x = 3`. Both are now decided by enclosures.
- **The final runs showed what a single run had not:** called once per cell the kernel was 15% to 70% slower than before G8, because every call prepared the tape again. What a call fixes is now kept with the tape.
- **A record of mine was wrong:** G9's module sizes were written with the plain and the SIMD build exchanged (plain 340,506, SIMD 338,725). Corrected in the specification and in G9's records; G8's were written the same way and are marked.
- **Two clippy remarks** on the final code (a needless borrow, a manual `is_multiple_of`) were fixed after the first full check; the checks were run again on the code as committed.

## Decisions of the user in this gate (2026-12-10 and 2026-12-11)

- The long run moves to K6; the fast paths are built in G10 with the same bits; short runs in Node only; the three limits stay provisional until K6; the bar is "not slower than before G8 on any workload", TypeScript reported beside.

## Not done here

- The long run by the published method, Chromium and WebKit, the limits' final values, the SPIKE1 row's text: K6.
- Not on a fast path: a remainder of a number by a form; the difference of two lines of one value; fractions with a part above 64 bits; cells with an unbounded end.
