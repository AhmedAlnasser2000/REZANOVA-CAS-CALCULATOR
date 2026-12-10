# Test cases of the IEEE 1788 working group's reference library

`libieeep1788_elem.k1.itl` is a part of `itl/libieeep1788_elem.itl` from ITF1788, the Interval Test Framework for
IEEE 1788 (https://github.com/oheim/ITF1788): the unit tests of libieeep1788, the working group's proof-of-concept
library, by Marco Nehmeier, converted to the ITL format by Oliver Heimlich.

- **Licence:** Apache License 2.0. The file keeps its copyright and licence header; the licence text is
  `LICENSE-APACHE-2.0.txt`. The rest of this repository is under its own licence (MIT); this file is not.
- **What was changed:** only removal. The test cases of the operations that GRAPH-KERNEL1 K1 has are kept unchanged
  (pos, neg, add, sub, mul, div, recip, sqr, sqrt, pown, sign, ceil, floor, trunc, roundTiesToEven, abs, min, max,
  each with and without decorations). The test cases of every other operation are removed. The file says so itself,
  after its header.
- **Use:** `tests/interval_ieee1788.rs` reads the file and checks the kernel's intervals and decorations against
  every case. It is an outside check: these expectations were written by others, for another library.
