# Gemini's review of the numerics plan, checked claim by claim

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Date: 2026-12-24. The review answers `gemini-review-handoff.md`. Each claim was checked against the paper or page it cites, our own records, or by arithmetic. **No speed was measured**, so every speed figure of the review stays unproved.

## Right, and adopted

1. **One big product for the Graeffe step is wrong.** A product only allows one linear scaling, and coefficients with uneven slopes need several. Fix: block multiplication (Johansson, IEEE Trans. Computers 2017, arXiv 1611.02831: scaling, then blocks, then exact integer products). Bui (arXiv 2610.00387, 2026, preprint) is real: relative error against the hull with a proof (Theorem 1), time O(np log(np)) (Theorem 2). It reports no implementation or timing.
2. **The bigint request broke a decision.** `isqrt_rem` is on the "not built" list of 2026-12-04. Corrected.
3. **Machine checks after N4 come too late.** The owner went further: everything in each gate.
4. **A "no information" ball** as its own state.
5. **π to more digits for huge angles** (log₂|x| + 2p + guard bits), and **log near 1** through the exact x − 1.
6. **An untrusted guess with one proved correction** for log and atan. The formulas and tail bounds given are right.
7. **Tests:** uneven and clustered polynomials, an accuracy ceiling, executable checks of each assumption about bigint, the budget checked before memory is taken.
8. **Tables checked entry by entry** from the one before.

## Wrong or overstated

| Claim | What the source or the arithmetic says |
|---|---|
| Even/odd squaring gives an immediate 2–3× on the 7.1 s | Imbach and Pan's paper, which X2 follows, already defines the step this way (arXiv 2102.10821, formula 6). Our count of 190,000 products includes it. Whether Graphing's prototype does it is asked. |
| Long steps must become resumable to restore the 2× bound | Not needed when costs are known before each step: run the method whose total would be smaller after its next step (roadmap §3, with the proof). |
| Convolution for Taylor shifts "now", about 10× faster than splitting in halves | Its own source says otherwise. Von zur Gathen and Gerhard (ISSAC 1997, tables 4 and 5): splitting in halves beat convolution at every size, 15.53 against 86.09 s at 1,024 coefficients, and convolution ran out of memory in the largest test. They recommend the simple method for small problems and halves for large ones. Kobel, Rouillier and Sagraloff (arXiv 1605.00410) also found careful simple methods faster in practice. The 1997 tests use far shorter numbers than ours, so N4 measures. |
| Kobel, Rouillier and Sagraloff §§3–4 give the exact shift and Möbius error bounds | Those sections describe the implementation and the experiments. Sagraloff and Mehlhorn's Lemma 17 (arXiv 1308.4088) gives growth rates without constants. N4 needs our own bounds. |
| Chirp-z evaluates at evenly spaced points in one convolution | Chirp-z needs points in geometric progression. One convolution is enough only from the falling-factorial basis or from known values. |
| 64 guard bits, "matching `arb_dot`" | Arb pads by 4 + ⌈log₂(N + 1)⌉ bits, 14 for 1,000 terms, then rounds up to whole words (arXiv 1901.04289, step 8). |
| One unit per dropped term is "looser than needed by 2^g" | It is the same bound: our unit is the window's last place. |
| Repeat sin only when \|f(x)\| < 2^(−p/2) | Breaks the promise between that and full size. At \|f\| = 2^(−p/3) the first pass gives an error of 2^(−p−g), and the promise asks for 2^(−p−p/3). The repeat must start at about 2^(−g). |
| Minimax polynomials halve the degree | On an interval of width 2^(−r) they gain about one bit per degree on top of the r + log₂ n bits each degree already gives: about 10% at r = 8. FLINT 3.7's paper does not use them. |
| A squaring path for 1 to 8 words matters for the Graeffe step | Little. Squaring a polynomial multiplies mostly different coefficients: at degree 870 about 870 of 190,000 products are squares of one number. Asked at low priority. |
| Bit-burst is not worth it, because precision stays under 5,000 bits | That limit is the review's own. The owner chose all sizes. |
| arXiv 2610.10253 covers bounded overshoots of steps | It proves that cyclic visiting orders are enough in the cow-path problem. It says nothing about step sizes. |
| WhyMP took 1–2 person-years; naming bigint as an assumption "matches WhyMP" | Four person-years (ISSAC 2020, abstract). WhyMP proves its multiplication, Karatsuba (`toom_22`) and `toom_32` included. |
| Imbach–Moroz is a breakthrough on tight clusters | The guarantee covers roots whose condition number is below 2^m, so well-conditioned ones (arXiv 2302.06244, 2023 version). Tight clusters are the opposite case. |
| Wide arithmetic "verified" with WebAssembly's `features.json` | That file lists Firefox behind a flag. MDN's notes for Firefox 155 say it is supported. Nothing in the plan depends on it. |
| The verified Descartes proof is directly reusable | The paper is real (ITP 2026, article 32) and covers exact Dsc and NewDsc in Isabelle/HOL, not the approximate ANewDsc that uses this crate. |

## Without a source

The effort for the proofs (3–6 and 6–12 person-months), the native cost of Chrome's switch points (10–25%), the cost band of 2–3.5×, the crossover degrees, and "80% of the proof work".

## Better machinery, and where it goes

- **Block multiplication:** N3.
- **Partial Taylor shifts,** which compute only the first coefficients: "a tremendous speedup" on tight clusters (Kobel, Rouillier and Sagraloff §3.2). The review missed it. N4, and a question to Graphing.
- **Static error bounds** (van der Hoeven, Lecerf and Minondo, hal-05105518, 2025, read in full): the average cost of balls falls from 3.67× that of plain floats to 1.49× for inputs inside fixed balls, and to 1.97× for any input. The second variant loses 3 to 6 bits. It needs one formula evaluated many times, and the paper uses hardware doubles. Later, and more for Graphing's own drawing code.
- **Proof tool:** Aeneas has mature Lean 4 output, and its README limits early exits from nested loops. hax calls its Rocq output experimental. Mathlib's interval tactic for exp and sin is on its roadmap for late 2026.

## Not read

- Imbach and Moroz, the 2025 journal version; van der Hoeven's 2008 report on stable multiplication; the 2023 WhyMP article. None is needed now.
- The QUIC paper on ResearchGate (the site refused). Our big-integer SIMD build already uses the instruction it recommends (`crates/rezanova-bigint/src/nat/lanes.rs`).
- The rest of the review's bibliography was not checked one by one.
