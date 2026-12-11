# K1, gate G10: the short run

Date: 2026-12-11. Status: **measured once, a short run.** These are the first figures of Graphing's Rust kernel beside today's TypeScript evaluator, taken to see whether the fast paths of G10 work. They are not the benchmark: the long run by the method of Barrett et al. (2017), on Node, Chromium and WebKit, is K6's (user, 2026-12-10). Every figure here is a short run's and is to be read with its spread.

Specification: [K1, gate G10](k1-core-spec.md). The program: `tools/graph-kernel/short-run.ts`.

## 1. What was measured, and how

- **Three states of the kernel's WebAssembly module** (the plain build): before G8 (commit `d0295caa`), after G9 (`9cfa61db`), and with the fast paths of G10. **Today's TypeScript evaluator** runs beside each on the same formulas and cells.
- **The kernel evaluates the tape of the true reading** (numbers as typed), which is what the app will give it. TypeScript evaluates its own plan of the same formula, in which a typed 0.1 is the nearest double.
- **Two ways of calling the kernel:** one call for the whole batch of cells, which is how the app will call it, and one call per cell, the worst case for what a call costs.
- **One process:** each way is run 15 times to warm up and then 25 times, the ways taking turns; the figure of the process is the median of the 25. **Five fresh processes per state,** the three states taking turns. A table entry is the median of the five processes' figures, with the least and the most of the five in brackets.
- **Unit:** nanoseconds per cell (per point for the explicit curves).
- **Machine:** Intel Core Ultra 7 265K, Linux, Node 24.19.0, Rust 1.100.1. The machine was not idle (a load of about 2.5 while the runs took place), and no core was reserved. This is one reason the figures are a short run's.

**The workloads:**

| Workload | Formulas | Cells per formula |
| --- | --- | --- |
| Implicit curves | the gallery's 13 formulas in x and y | a view of 32 × 32 cells, round ([−10, 10]²) and panned ([−7.3, 12.9] × [−4.1, 6.7]) |
| Explicit curves at points | the gallery's 9 formulas in x | 2,048 points |
| A curve with sliders | the gallery's formula with sliders | 32 × 32 cells, one slider value (0.3) |
| A sweep of a slider | the same | 16 values a tenth apart, each a call of its own on 16 × 16 cells; once more with a shortened tape made for every cell and released |
| Lists | the corpus's 5 list tapes (kernel only) | 16 × 16 cells |
| Two levels of cells | the 13 implicit formulas | 256 cells, then the four quarters of each, on the full tape or on the cell's shortened tape |
| Six small cases | `0.5·x + 2`, `0.1·x + 0.3`, `mod(x, 0.1)`, `floor(0.1·x + 0.3)`, `x^3`, `x^7` | 1,024 cells with round edges ([−8, 8]) and 1,024 with edges that are not round ([−7.3, 12.9]) |

## 2. The bar

The user's bar for G10 (2026-12-11): **on every workload the kernel with the fast paths is not slower than the kernel was before G8,** within the run's spread. TypeScript's figures are reported beside, not required. A missed bar is reported with its figures and decided by the user.

## 3. Figures: one call per batch

| Workload | Before G8 | After G9 | With the fast paths | Ratio to before G8 | TypeScript |
| --- | --- | --- | --- | --- | --- |
| implicit curves, round view | 313 (310 to 325) | 834 (819 to 879) | 299 (287 to 304) | 0.96 | 952 (935 to 981) |
| implicit curves, panned view | 693 (673 to 715) | 1437 (1406 to 1468) | 350 (342 to 356) | 0.50 | 939 (925 to 1001) |
| explicit curves at points | 166 (158 to 174) | 707 (695 to 769) | 175 (169 to 181) | 1.05 | 222 (212 to 232) |
| a curve with sliders | 591 (563 to 603) | 1170 (1142 to 1206) | 191 (189 to 192) | 0.32 | 533 (513 to 572) |
| lists | 846 (811 to 873) | 2849 (2842 to 3071) | 803 (772 to 807) | 0.95 | — |
| a sweep of a slider | 588 (560 to 590) | 1015 (983 to 1034) | 198 (195 to 201) | 0.34 | 520 (511 to 552) |
| a sweep of a slider, shortened tapes made | 917 (874 to 925) | 1332 (1283 to 1357) | 497 (484 to 500) | 0.54 | — |
| two levels of cells, full tape | 429 (410 to 431) | 1016 (995 to 1047) | 398 (395 to 402) | 0.93 | — |
| two levels of cells, shortened tapes | 493 (472 to 497) | 1085 (1066 to 1116) | 468 (466 to 471) | 0.95 | — |
| `0.5·x + 2`, round edges | 297 (289 to 313) | 591 (581 to 609) | 153 (148 to 154) | 0.52 | 266 (257 to 271) |
| `0.5·x + 2`, edges not round | 295 (286 to 313) | 768 (758 to 780) | 154 (148 to 155) | 0.52 | 266 (262 to 269) |
| `0.1·x + 0.3`, round edges | 304 (299 to 325) | 756 (750 to 766) | 180 (171 to 182) | 0.59 | 270 (260 to 277) |
| `0.1·x + 0.3`, edges not round | 305 (300 to 327) | 967 (945 to 994) | 177 (172 to 179) | 0.58 | 262 (260 to 269) |
| `mod(x, 0.1)`, round edges | 236 (228 to 243) | 1166 (1145 to 1201) | 254 (246 to 257) | **1.08** | 203 (197 to 213) |
| `mod(x, 0.1)`, edges not round | 234 (231 to 249) | 1570 (1530 to 1597) | 246 (238 to 249) | 1.05 | 192 (190 to 194) |
| `floor(0.1·x + 0.3)`, round edges | 330 (311 to 344) | 1552 (1520 to 1647) | 330 (327 to 332) | 1.00 | 313 (310 to 379) |
| `floor(0.1·x + 0.3)`, edges not round | 328 (313 to 341) | 2031 (1985 to 2072) | 329 (320 to 330) | 1.00 | 308 (304 to 373) |
| `x^3`, round edges | 127 (120 to 128) | 155 (149 to 158) | 115 (114 to 115) | 0.91 | 293 (292 to 380) |
| `x^3`, edges not round | 605 (589 to 622) | 667 (636 to 684) | 145 (145 to 147) | 0.24 | 292 (284 to 377) |
| `x^7`, round edges | 186 (184 to 193) | 225 (216 to 228) | 144 (143 to 144) | 0.77 | 294 (285 to 382) |
| `x^7`, edges not round | 1029 (1015 to 1068) | 1097 (1064 to 1142) | 193 (189 to 194) | 0.19 | 291 (285 to 378) |

**Against the bar:** 18 of the 21 rows are at or below the level before G8. Three are above it:

- **`mod(x, 0.1)` on round edges, 8% above, and the two ranges do not meet** (246 to 257 against 228 to 243). This row misses the bar.
- **`mod(x, 0.1)` on edges that are not round (5%) and the explicit curves at points (5%)** are above with ranges that overlap; within this run's spread they cannot be told from the level before G8.

**Why the remainder is where it is.** Before G8 a remainder by 0.1 was one remainder of doubles, by the two doubles around 0.1; it could not tell on which tooth a cell's edge lies (the loss that G7a found). Now the tooth is known and each end of the remainder is one exact rounding with one division by 10. After G9 that took 1,166 to 1,570 ns; it takes 246 to 254.

## 4. Figures: one call per cell

| Workload | Before G8 | After G9 | With the fast paths | Ratio to before G8 |
| --- | --- | --- | --- | --- |
| implicit curves, round view | 465 (455 to 472) | 1245 (1237 to 1329) | 475 (462 to 479) | 1.02 |
| implicit curves, panned view | 848 (827 to 879) | 1848 (1797 to 1879) | 542 (530 to 551) | 0.64 |
| explicit curves at points | 290 (276 to 295) | 1073 (1051 to 1162) | 309 (302 to 314) | **1.06** |
| a curve with sliders | 824 (775 to 825) | 2014 (1934 to 2058) | 391 (375 to 391) | 0.47 |
| lists | 1027 (984 to 1055) | 3176 (3146 to 3410) | 995 (962 to 1001) | 0.97 |
| `0.5·x + 2`, round edges | 454 (434 to 462) | 1080 (1053 to 1103) | 304 (291 to 309) | 0.67 |
| `0.5·x + 2`, edges not round | 451 (441 to 464) | 1256 (1242 to 1282) | 309 (299 to 314) | 0.68 |
| `0.1·x + 0.3`, round edges | 460 (452 to 476) | 1248 (1232 to 1264) | 338 (332 to 350) | 0.73 |
| `0.1·x + 0.3`, edges not round | 460 (445 to 476) | 1459 (1423 to 1494) | 323 (318 to 328) | 0.70 |
| `mod(x, 0.1)`, round edges | 389 (381 to 397) | 1543 (1506 to 1663) | 419 (409 to 424) | **1.08** |
| `mod(x, 0.1)`, edges not round | 387 (376 to 399) | 1975 (1895 to 2107) | 413 (398 to 417) | 1.07 |
| `floor(0.1·x + 0.3)`, round edges | 487 (462 to 491) | 2083 (2013 to 2158) | 496 (492 to 499) | **1.02** |
| `floor(0.1·x + 0.3)`, edges not round | 502 (478 to 512) | 2567 (2498 to 2631) | 518 (495 to 519) | 1.03 |
| `x^3`, round edges | 272 (256 to 273) | 326 (318 to 338) | 286 (284 to 291) | **1.05** |
| `x^3`, edges not round | 767 (746 to 784) | 868 (847 to 892) | 306 (301 to 310) | 0.40 |
| `x^7`, round edges | 321 (314 to 327) | 406 (383 to 410) | 305 (304 to 306) | 0.95 |
| `x^7`, edges not round | 1219 (1181 to 1244) | 1324 (1279 to 1349) | 355 (353 to 356) | 0.29 |

**Against the bar:** 10 of the 17 rows are at or below the level before G8. Four are above it with ranges that do not meet (in bold: 2% to 8%), and three are above with ranges that overlap (2% to 7%). A call costs a little more than before G8 because the store now also looks up what the last call fixed of the tape; a tape's own work per cell is the same as in §3.

## 5. Against TypeScript

Not a bar, and not a like-for-like comparison: the kernel rounds every bound exactly in both directions and proves what it claims, and it reads numbers as typed. With that said, as one batch the kernel with the fast paths takes less time per cell than today's evaluator on the implicit curves (about a third), the explicit curves, the sliders, the lines and the powers, and more on two of the small cases: the remainder `mod(x, 0.1)` (254 against 203, 246 against 192) and the step `floor(0.1·x + 0.3)` (330 against 313).

## 6. How often a fast path gives up

Counted natively on the same tapes and cells, with an interval type that counts (the same code as the module's; `tests/support/counted.rs` holds such a type for the tests):

- **No line and no decision of any workload went to the fractions.** On the 59,648 cells of the workloads (the slider sweep and the two levels not counted), the tightest enclosures of a form's ends were asked for 53,583 times and given at once every time but 112.
- **Those 112** are in one list formula, `[x, x², √x]` times its length, on the cells left of zero, where `√x` has no value: there is no end to give, and the exact ends answer "no value" at once, without a fraction.
- **A remainder's tooth was guessed 2,048 times,** and the guess, checked exactly, stood or was corrected by one tooth every time. 47 times the check asked for a second line (an end exactly on a tooth's edge, or a guess one tooth off): 46 on the round edges, once on the others.

A test keeps this true (`the_usual_cases_are_answered_without_fractions`, 14 formulas on 512 cells each): a fast path that stops answering changes no result, so only a count shows it.

## 7. What these figures do not say

- They are one machine's, in Node only, from 15 processes of about ten seconds each. The spread between processes is in the brackets; the spread between days, machines and engines is not measured.
- They say nothing of Chromium or WebKit, of the top compiler tier of each engine, or of the app: the kernel is not used by the app before K6.
- The three limits (tapes per instance, a list's length, an exact number's length) are not judged by them; their final values follow K6's long run (user, 2026-12-11).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- attribution_basis: live
