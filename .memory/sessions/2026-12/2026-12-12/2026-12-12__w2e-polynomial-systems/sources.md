# W2e sources for the handoff (decision 69)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live


The handoff is written only after every source here has been read (user, 2026-12-12). This environment reaches no paper host: arXiv, HAL, publishers and archives are all refused by the network proxy. The repository's environment allows arxiv.org, but this session cannot move to it. The user brought sources in seven batches, then closed the reading (decision 71). Status: **held** (in this session's uploads) or **not brought**.

## Q1. The trace form, characteristic polynomials and the RUR (the quotient's linear algebra)

| # | Source | Why | Status |
| --- | --- | --- | --- |
| 1 | F. Rouillier, "Solving zero-dimensional systems through the rational univariate representation", AAECC 9(5) (1999) 433–461 (also Inria report RR-3426, 1998, on HAL) | The RUR we implement; traces from the multiplication matrices | held (batch 7, read) |
| 2 | P. Pedersen, M.-F. Roy, A. Szpirglas, "Counting real zeros in the multivariate case", *Computational Algebraic Geometry*, Progress in Math. 109, Birkhäuser (1993) 203–224 | Hermite's quadratic form from traces; our real count | not brought; its main theorem is read in Cox 2020 (batch 7) |
| 3 | S. Basu, R. Pollack, M.-F. Roy, *Algorithms in Real Algebraic Geometry*, 2nd ed. (the free updated edition on M.-F. Roy's page) | The chapters on Hermite's quadratic form, the characteristic polynomial (Berkowitz) and zero-dimensional systems (the univariate representation) | not brought; covered only by Basu's 2014 survey (batch 7) |
| 4 | M. Noro, K. Yokoyama, "A modular method to compute the rational univariate representation of zero-dimensional ideals", J. Symbolic Comput. 28 (1999) 243–263 | A modular RUR with its correctness check: decision 66's design | not brought; its method and proofs are read in Noro's notes, chapter 11 (batch 8) |
| 5 | A. Bostan, B. Salvy, É. Schost, "Fast algorithms for zero-dimensional polynomial systems using duality", AAECC 14 (2003) 239–272 | Traces and power projections without dense matrix powers | held (batch 6, read) |
| 6 | X. Dahan, É. Schost, "Sharp estimates for triangular sets", ISSAC 2004, 103–110 | Coefficient sizes of the representations; why gᵥ/g′ is smaller than the inverted form | held (batch 6, read) |
| 7 | J.-C. Faugère, P. Gianni, D. Lazard, T. Mora, "Efficient computation of zero-dimensional Gröbner bases by change of ordering", J. Symbolic Comput. 16 (1993) 329–344 | FGLM: the multiplication matrices from normal forms | not brought |
| 8 | J.-C. Faugère, C. Mou, "Sparse FGLM algorithms", J. Symbolic Comput. 80 (2017) 538–569 (arXiv:1304.1238) | Minimal polynomials of sparse multiplication matrices (Wiedemann), the RUR's f | held (fetched from arXiv, read) |
| 9 | J.-G. Dumas, C. Pernet, Z. Wan, "Efficient computation of the characteristic polynomial", ISSAC 2005, 140–147 (arXiv:cs/0501074) | Characteristic polynomials over ℤ and modulo primes; Hessenberg and Krylov methods | held (fetched from arXiv, read) |
| 10 | M. Monagan, "Maximal quotient rational reconstruction: an almost optimal algorithm for rational reconstruction", ISSAC 2004, 243–249 | Rational reconstruction (decision 66) | held (batch 5, read) |
| 11 | P. S. Wang, M. J. T. Guy, J. H. Davenport, "P-adic reconstruction of rational numbers", SIGSAM Bull. 16(2) (1982) 2–3 | The classical rational reconstruction | held (batch 5, read) |
| 12 | J. Berthomieu, C. Eder, M. Safey El Din, "msolve: a library for solving polynomial systems", ISSAC 2021 (arXiv:2104.03572) | The whole modular pipeline we measure against | held |
| 13 | J. Berthomieu, V. Neiger, M. Safey El Din, "Faster change of order algorithm for Gröbner bases under shape and stability assumptions", ISSAC 2022 (arXiv:2202.09226) | msolve's change of order and parametrization | held (fetched from arXiv, read) |
| 36 | J. Böhm, W. Decker, C. Fieker, G. Pfister, "The use of bad primes in rational reconstruction", Math. Comp. 84 (2015) 3013–3027 | Rational reconstruction when some primes are bad (decision 66) | not brought |

## Q2. A cheaper membership certificate than tracked cofactors

| # | Source | Why | Status |
| --- | --- | --- | --- |
| 14 | F. Winkler, "A p-adic approach to the computation of Gröbner bases", J. Symbolic Comput. 6 (1988) 287–304 | Lucky primes and lifting | not brought |
| 15 | F. Pauer, "On lucky ideals for Gröbner basis computations", J. Symbolic Comput. 14 (1992) 471–482 | When a modular basis certifies the rational one | not brought |
| 16 | E. A. Arnold, "Modular algorithms for computing Gröbner bases", J. Symbolic Comput. 35 (2003) 403–419 | Modular bases and their final checks | not brought; its theorem is read as Theorem 2.4 of 17, and Parisse cites its Theorem 7.1 |
| 17 | N. Idrees, G. Pfister, S. Steidel, "Parallelization of modular algorithms", J. Symbolic Comput. 46 (2011) 672–684 | Singular's `modStd` and its verification tests (used in the suite's cross-checks) | held (batch 4, read) |
| 18 | C. Traverso, "Gröbner trace algorithms", ISSAC '88, LNCS 358 (1989) 125–138 | Traces of a run, replayed modulo primes | **to bring (decision 74)**; its trace lifting is read second-hand in Noro's notes (batch 8) |
| 35 | S. Gao, F. Volny IV, M. Wang, "A new framework for computing Gröbner bases", Math. Comp. 85 (2016) 449–465 | The cover criterion: checking a signature basis without S-pair reductions | held (batch 10: the IACR ePrint 2010/641 version, read; its cover theorem is checked against Lu–Wang–Xiao–Zheng 2025) |

## Q3. F4 against multi-modular Buchberger (and the walk)

| # | Source | Why | Status |
| --- | --- | --- | --- |
| 19 | J.-C. Faugère, "A new efficient algorithm for computing Gröbner bases (F4)", J. Pure Appl. Algebra 139 (1999) 61–88 | F4 | held (batch 8, read) |
| 20 | B. H. Roune, M. Stillman, "Practical Gröbner basis computation", ISSAC 2012 (arXiv:1206.6940) | Implementation choices measured | held (batch 3, read) |
| 21 | C. Eder, J.-C. Faugère, "A survey on signature-based algorithms for computing Gröbner bases", J. Symbolic Comput. 80 (2017) 719–784 (arXiv:1404.1774) | F5 and signatures against F4 | held (batch 3, read) |
| 22 | S. Collart, M. Kalkbrener, D. Mall, "Converting bases with the Gröbner walk", J. Symbolic Comput. 24 (1997) 465–469 | The walk (decision 33's candidate) | not brought |

## Q4. Matching claimed coordinates to the RUR's roots

| # | Source | Why | Status |
| --- | --- | --- | --- |
| 23 | Y. Bouzidi, S. Lazard, G. Moroz, M. Pouget, F. Rouillier, M. Sagraloff, "Improved algorithms for solving bivariate systems via rational univariate representations" (Inria report) | Isolating boxes from an RUR, with certified evaluation | held |
| 24 | A. Kobel, F. Rouillier, M. Sagraloff, "Computing real roots of real polynomials … and now for real!" (arXiv:1605.00410) | Isolation used with the RUR in practice | held |

Number 1 (Rouillier 1999) also serves Q4.

## Q5. Positive-dimensional systems that are not triangular (decision 70)

Today a positive-dimensional system is solved only when its lex basis is already triangular: one polynomial in the last free targets, with the others linear in it. Anything else is refused, Cyclic-4 among them. The question is how to split such a system into pieces that the parametric answer can describe, exactly, over ℂ and over ℝ.

| # | Source | Why | Status |
| --- | --- | --- | --- |
| 25 | D. Lazard, "A new method for solving algebraic systems of positive dimension", Discrete Appl. Math. 33 (1991) 147–160 | Triangular decomposition of positive-dimensional systems | held (batch 2, read) |
| 26 | M. Kalkbrener, "A generalized Euclidean algorithm for computing triangular representations of algebraic varieties", J. Symbolic Comput. 15 (1993) 143–167 | Regular chains by a generalized Euclid | not brought |
| 27 | P. Aubry, D. Lazard, M. Moreno Maza, "On the theories of triangular sets", J. Symbolic Comput. 28 (1999) 105–124 | Which triangular sets describe a variety exactly | not brought |
| 28 | C. Chen, M. Moreno Maza, "Algorithms for computing triangular decomposition of polynomial systems", J. Symbolic Comput. 47 (2012) 610–642 | Maple's RegularChains decomposition, as implemented | held (batch 2, read) |
| 29 | P. Gianni, B. Trager, G. Zacharias, "Gröbner bases and primary decomposition of polynomial ideals", J. Symbolic Comput. 6 (1988) 149–167 | Decomposition through Gröbner bases, the route nearest today's code | held (batch 2, read) |
| 30 | H. Kredel, V. Weispfenning, "Computing dimension and independent sets for polynomial ideals", J. Symbolic Comput. 6 (1988) 231–247 | Dimension and the free unknowns from leading terms | brought 2026-12-13 (the user's PDF); read in full, batch 11 |
| 31 | W. Decker, G.-M. Greuel, G. Pfister, "Primary decomposition: algorithms and comparisons", *Algorithmic Algebra and Number Theory*, Springer (1999) 187–220 | The methods compared, with Singular's experience | held (batch 1, read) |
| 32 | G. Lecerf, "Computing the equidimensional decomposition of an algebraic closed set by means of lifting fibers", J. Complexity 19 (2003) 564–596 | Equidimensional decomposition without full primary decomposition | held (batch 1, read) |
| 33 | F. Rouillier, M.-F. Roy, M. Safey El Din, "Finding at least one point in each connected component of a real algebraic set defined by a single equation", J. Complexity 16 (2000) 716–750 | Over ℝ: deciding that a real component is not empty | held (batch 1, read) |
| 34 | M. Safey El Din, É. Schost, "Polar varieties and computation of one point in each connected component of a smooth real algebraic set", ISSAC 2003, 224–231 | The same, by polar varieties | held (batch 1, read) |

**Batch 1** (2026-12-12) also brought Bernasconi, Mayr, Mnuk, Raab, "Computing the dimension of a polynomial ideal" (TU München, 2002), which is not on the list. It is theoretical (dimension in polynomial space); the practical method is source 30, still to bring. arxiv.org and hal.science were added to the Default environment (user, 2026-12-12).

**Fetched from arXiv** (2026-12-12, after the user allowed arxiv.org): 8, 9, 13, 20 and 21. HAL's document links redirect to inria.hal.science, which the network does not allow, so 1 (Rouillier's RR-3426, HAL `inria-00073264`) still needs bringing.

**Batch 2** (2026-12-12) brought 25, 28 and 29. It also brought two sources not on the list: Li, Moreno Maza, Schost, "Fast arithmetic for triangular sets: from theory to practice" (J. Symbolic Comput. 44, 2009), and Bächler, Gerdt, Lange-Hegermann, Robertz, "Algorithmic Thomas decomposition of algebraic and differential systems" (arXiv:1108.0817).

**Batch 3** (2026-12-12) brought the published versions of 20 and 21. It also brought three sources not on the list: Faugère's F5 report (version 1.2 of the ISSAC 2002 paper); Dönch, "Characterization of relative Gröbner bases" (J. Symbolic Comput. 55, 2013); and Kim, Paek, Kim, Byon, "An algorithm for computing Gröbner basis and the complexity evaluation" (arXiv:1507.03217). 8, 9 and 13 (fetched from arXiv) were read after batch 4.

**Batch 4** (2026-12-12) brought 17. It also brought four sources not on the list: Hofstadler, Levandovskyy, "Modular algorithms for computing Gröbner bases in free algebras" (arXiv:2502.11606); Moreno Maza, "Modular algorithms for computing triangular decompositions of polynomial systems" (invited-talk abstract); Suzuki, "Computing Gröbner bases within linear algebra and its implementation" (ISSAC 2009 poster); and Ma, "A new type of Gröbner basis and its complexity" (arXiv:2202.09493). The notes suggest two additions, for the user to decide: Gao–Volny–Wang (Math. Comp. 85, 2016) and Böhm–Decker–Fieker–Pfister (Math. Comp. 84, 2015).

**35 and 36 added** (user, 2026-12-12: "yes add both"), as the batch-4 notes suggested.

**Batch 5** (2026-12-12) brought 10 and 11, and again the arXiv version of 13, which is identical to the file already read. It also brought two sources not on the list: Pauer, "Gröbner bases with coefficients in rings" (J. Symbolic Comput. 42, 2007), and Abbott, Bigatti, Robbiano, "Ideals modulo a prime" (arXiv:1801.06112v3).

**Batch 6** (2026-12-12) brought 5 and 6, and again the arXiv versions of 8 and 9 (identical to the files already read). It also brought one source not on the list: Dehghani Darmian, Hashemi, "Parametric FGLM algorithm" (J. Symbolic Comput. 82, 2017).

**Batch 7** (2026-12-12, the last) brought 1 (Rouillier's RR-3426, read from page images). It also brought three sources not on the list: Parisse, "Certifying a probabilistic parallel modular algorithm for rational univariate representation" (arXiv:2106.10912v3); Cox, "Stickelberger and the eigenvalue theorem" (arXiv:2007.12573v3); and Basu, "Algorithms in real algebraic geometry: a survey" (arXiv:1409.1534v1).

**The reading is closed** (user, 2026-12-12: "last batch. tell me the result and final picture for gemeni so we see his suggestions where relevant"; decision 71, which amends decision 69). Never brought: 2, 3, 4, 7, 14, 15, 16, 18, 19, 22, 26, 27, 30, 35 and 36.
- 2, 3, 16 and 35 are covered in part by other sources, as their rows say.
- The handoff lists every one of them as unread, so the review can say which matter.

**After Gemini's review** (decision 74; user, 2026-12-12: "Read all three first"): 18, 19 and 35 are to be brought and read before spec §8's design is written. Gao–Volny–Wang is not on arXiv (searched 2026-12-12).

**Batch 8** (2026-12-12, after the review) brought 19 (F4). It also brought three sources not on the list:
- Noro, 計算機代数入門 (lecture notes, 2005), whose chapters 10–11 give Traverso's trace lifting (18) and Noro–Yokoyama's modular RUR (4) with proofs;
- Hashemi, Kapur, "A new algorithm for Gröbner bases conversion" (J. Symbolic Comput., 2024);
- Bodrato, Zanoni, "Intervals, syzygies, numerical Gröbner bases: a mixed study" (CASC 2006).

Gao–Volny–Wang (35) is still to bring.

**Batch 9** (2026-12-12) brought arXiv:2202.05742v3 as a candidate for 35. It is not Gao–Volny–Wang. It is Verron, "On the computation of Gröbner bases for matrix-weighted homogeneous systems" (2024), which cites Gao–Volny–Wang as "Math. Comp. 85, 449–465, doi:10.1090/mcom/2969". 35 is still to bring.

**Batch 10** (2026-12-12) brought 35 in its earlier version: Gao, Volny, Wang, "A new algorithm for computing Gröbner bases" (IACR ePrint 2010/641). Its Theorem 2.3(c) is the cover criterion. It also brought Lu, Wang, Xiao, Zheng, "Signature-based standard basis algorithm under the framework of GVW algorithm" (J. Symbolic Comput. 127, 2025), which restates the theorem as Gao et al. 2016's Theorem 2.4.

Decision 74's three sources are now read: 19 and 35 directly, and 18 second-hand in Noro's notes.

**After Gemini's second review** (2026-12-13; spec §8.12, decision 94): sources asked for, none on arXiv unless stated.
- **Brought by the user (2026-12-13) and read in full, batch 12:** D. Kapur, Y. Sun, D. Wang, "A new algorithm for computing comprehensive Gröbner systems", ISSAC 2010, 29–36; and the journal version "An efficient method for computing comprehensive Gröbner bases", J. Symbolic Comput. 52 (2013) 124–142. Neither is on arXiv.
- **Related and open:** D. Kapur, Y. Yang, "An algorithm for computing a minimal comprehensive Gröbner basis of a parametric polynomial system" (arXiv:2003.07957). It builds on Kapur–Sun–Wang, so it is fetched to read meanwhile.
- **For step 5, if chosen:** M. Sagraloff, K. Mehlhorn, "Computing real roots of real polynomials", J. Symbolic Comput. 73 (2016) 46–86; F. Rouillier, P. Zimmermann, "Efficient isolation of polynomial's real roots", J. Comput. Appl. Math. 162 (2004) 33–50.
- **For ipp, if chosen:** E. A. Arnold, "Modular algorithms for computing Gröbner bases", J. Symbolic Comput. 35 (2003) 403–419 (source 16).

**For step 5** (decision 97, 2026-12-13):
- **M. Sagraloff, K. Mehlhorn, "Computing real roots of real polynomials"** (J. Symbolic Comput. 73, 2016, 46–86): fetched from arXiv (1308.4088), to be read.
- **F. Rouillier, P. Zimmermann, "Efficient isolation of polynomial's real roots"** (J. Comput. Appl. Math. 162, 2004, 33–50): to be brought by the user. HAL's links redirect to inria.hal.science, which this network does not allow.
- **Source 24, Kobel–Rouillier–Sagraloff** (arXiv:1605.00410): held. Its Algorithm 5 is to be re-read for where it draws at random.

