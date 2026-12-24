# Frozen test data

Reference values made **once** by outside programs (MPFR, FLINT) and kept as plain files. Those programs never run in our tests or in the app (owner, 2026-12-24). There is no data yet: the first files come with gate N6.

**Rules for every file here**
- **Text, one case per line,** with a first line that names the columns. Numbers are exact: integers, or `mantissa exponent` for m·2^e, in decimal. Never a rounded decimal fraction.
- **An entry in the table below,** in the same commit as the file.
- **Values from one program are checked by a second one** before they are frozen.
- **The programs that write the files stay outside the repository.** The command, the version and the seed are enough to make a file again.
- **A test that disagrees with a frozen value is investigated.** The value is never edited to make a test pass.

| File | Contents | Program and version | Checked with | Command and seed | SHA-256 |
|---|---|---|---|---|---|
| none yet | | | | | |
