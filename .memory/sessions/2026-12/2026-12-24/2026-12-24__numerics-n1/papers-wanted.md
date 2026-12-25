# Papers we could not open

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: three readers (subagents of the same session, same model)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Date: 2026-12-24. From three readers, merged; WhyMP (ISSAC 2020) is left out because the owner supplied it earlier (it works with 64-bit digits only). **Nothing decided for N1 rests on any of these.** The owner has offered to bring them.

## A. Worth having first

1. F. Johansson, *Arb: a C library for ball arithmetic*, ACM Communications in Computer Algebra 47, 2013, doi 10.1145/2576802.2576828. Did Arb first use odd mantissas like ours, and why did it stop?
2. E. Goldweber, W. Yu, S. A. Vakil Ghahani, M. Kapritsos, *IronSpec: Increasing the Reliability of Formal Specifications*, OSDI 2024, https://www.usenix.org/conference/osdi24/presentation/goldweber. How to find theorems that say too little.
3. P. Gaudry, A. Kruppa, P. Zimmermann, *A GMP-based implementation of Schönhage–Strassen's large integer multiplication algorithm*, ISSAC 2007, doi 10.1145/1277548.1277572, https://hal.science/inria-00126462v2/document. How the time of large products follows their size (N4).

## B. For N2, rounding and balls

4. L. Fousse, G. Hanrot, V. Lefèvre, P. Pélissier, P. Zimmermann, *MPFR: A multiple-precision binary floating-point library with correct rounding*, ACM TOMS 33(2), 2007, https://inria.hal.science/inria-00070266.
5. V. Lefèvre, *The generic multiple-precision floating-point addition with exact rounding*, RNC 6, 2004, pp. 135–145.
6. G. E. Collins, W. Krandick, *Multiprecision floating point addition*, ISSAC 2000, pp. 71–77.
7. R. Rieu-Helft, *A Why3 proof of GMP algorithms*, Journal of Formalized Reasoning, 2019, doi 10.6092/issn.1972-5787/9730.
8. S. Boldo, G. Melquiond, *Flocq: A Unified Library for Proving Floating-Point Algorithms in Coq*, https://inria.hal.science/inria-00534854.

## C. For N4, work costs and turns

9. D. G. Kirkpatrick, *Hyperbolic dovetailing*, ESA 2009, doi 10.1007/978-3-642-04128-0_46.
10. Y. Azar, A. Z. Broder, M. S. Manasse, *On-line choice of on-line algorithms*, SODA 1993, pp. 432–440.
11. J. van der Hoeven, *The truncated Fourier transform and applications*, ISSAC 2004, pp. 290–296.

## D. Can be skipped

Kruppa's thesis (Nancy 2010); Luby, Sinclair, Zuckerman (IPL 1993); Gomes, Selman (2001); Goyal, Vin, Cheng (1997); Melquiond (Inf. Comput. 2012); Cortadella, Llabería (IEEE TC 1992); Schmookler, Nowka (ARITH 2001); Conway, *On Numbers and Games*; Murakami (2010); Jebelean (1993); Ho's thesis (2024); Rieu-Helft's thesis (2020); Erbsen et al. (IEEE S&P 2019); HACL×N (CCS 2020); Myreen, Curello (CPP 2013); Fonseca et al. (EuroSys 2017); the Runtime Verification blog post. Details in the readers' reports.
