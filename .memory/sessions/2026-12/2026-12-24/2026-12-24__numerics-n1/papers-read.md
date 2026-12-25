# The owner's papers, and what they say about N1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: readers of the literature (subagents of the same session)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Date: 2026-12-24. The owner brought twelve papers. The session read the first in full, the second and third mostly, and looked in the others only for the questions of `papers-wanted.md`.

| Paper | What it says for us |
|---|---|
| Johansson, *Arb: a C library for ball arithmetic*, 2013 | Numbers are m·2^e with integers that grow as needed; small ones need no heap. The paper states no unique form and no reason against one. Radii have 30 bits. "The drawback is some overhead at precisions up to a few hundred digits." A block method for polynomials of uneven size (for N3) |
| Goldweber and others, *IronSpec*, OSDI 2024 | Proofs are only as strong as their specifications. Three ways to test one: does it constrain every output and depend on every input; prove concrete cases it must accept and reject; strengthen it and see whether the proof still passes. "It is vital to specify the expected values for all sub-fields of the output." **Adopted:** n1-spec §5, points 1 and 2 |
| Gaudry, Kruppa, Zimmermann, ISSAC 2007 | The time curves for different transform lengths "can intersect several times", so the authors tune by word intervals. One smooth cost formula cannot fit exactly (N4) |
| Rieu-Helft, *A Why3 proof of GMP algorithms*, 2019 | Comparison is stated as we state it (greater, equal, less) and proved from the top digit down. 64-bit digits only. About 8,500 lines of annotations and proofs for 4,500 lines of program |
| Polubelova and others, *HACL×N*, CCS 2020 | One generic program, verified once and specialized to several word sizes. Our tool gives two translated programs, so we share the lemmas instead |
| Boldo, Melquiond, *Flocq*, 2011 | One canonical exponent for each value ("we need both a unique canonical representation … and a definition of ties to even"). For N2 |
| Fousse and others, *MPFR*, 2005 report | Mantissa in [1/2, 1), top bit always 1. For N2 |
| Lefèvre, 2004 | Which trailing bits decide a rounding, and in which order to read them. A complete proof "would also be very hard to read and check (unless it could be mechanically checked)". For N2 |
| Collins, Krandick, *Multiprecision floating point addition*, 2000 | Statistics from real root isolation: almost all additions in the Descartes method have equal signs. For N2 |
| Azar, Broder, Manasse, 1993 | Taking turns in single steps costs at most k times the fastest of k methods, and no deterministic rule does better. It does not treat large steps |
| Angelopoulos and others, *Multi-target ray searching*, 2014 (in place of Kirkpatrick 2009) | Explains hyperbolic dovetailing for many methods. Nothing better for two |
| van der Hoeven, *The truncated Fourier transform*, 2004 | Removes the jumps of the cost at powers of two. For N4 |

**None of them changes N1's design.**
