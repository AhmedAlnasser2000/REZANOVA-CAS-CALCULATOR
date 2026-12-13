# W2e step 5: the recorded vectors that change (decisions 100 and 102)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

**Why they change:** real isolation now starts from the smaller of Cauchy's root bound and Fujiwara's, rounded to 2^(k+1) (decisions 100 and 102). Where Fujiwara's is smaller, the subdivision's isolating intervals change.

**What changes:** only the interval around the same real root, its refinement endpoints, or the certified disk of the same complex root.

**Status:** approved by the user (decision 102) and re-recorded. Each line takes the engine's referee-mode output, and only where the recorded output equalled the report's expected text (a scratch re-record script). The tallies are unchanged.

## How each change was checked

- **Mechanically, for every pair** of old and new output: the JSON differs only at `lo`, `hi` or `refined`, at a root's interval in the document (`lo`/`hi`), at the copy LaTeX that writes that interval, or at a complex result's disk.
- **The rows on screen** (`presentations.*.rows`) are identical in every response.
- **Every changed complex disk** has the same polynomial and meets the old disk, with radii below 10⁻¹⁴: the same root.

## Responses: 72 entries, 37 runs (each also through the page)

L1120/complex, L1308/complex, L1310/complex, L1453/complex, L412/complex, L896/complex, L901/complex, L940/complex, L961/complex, P11/complex, E7/real, L1002/real, L1009/real, L1022/real, L1023/real, L1030/real, L1038/real, L1120/real, L1308/real, L1310/real, L1348/real, L1453/real, L262/real, L280/real, L281/real, L412/real, L438/real, L854/real, L896/real, L901/real, L920/real, L940/real, L944/real, L961/real, P11/real, Q2/real, S4/real.

**The copy LaTeX changes in 19 runs:** E7/real, L1022/real, L1023/real, L1120/complex, L1120/real, L1308/complex, L1308/real, L1310/complex, L1310/real, L412/complex, L438/real, L854/real, L940/complex, L940/real, L944/real, L961/complex, L961/real, Q2/real, S4/real. For example, S4/real's "the real root of 9r₁⁴ − 664r₁³ + 16680r₁² − 151712r₁ + 226576 = 0 in (0, 25177/2048)" becomes "… in (0, 16)".

## Polynomial decisions: 18

P11/real, P11/complex, L281/real, L896/real, L896/complex, L901/real, L901/complex, L920/real, L940/real, L940/complex, L1120/real, L1120/complex, L1308/real, L1308/complex, L1310/real, L1310/complex, L1453/real, L1453/complex.

## Base vectors: 78

corpus-21, corpus-24, corpus-25, corpus-26, corpus-27, corpus-28, corpus-29, corpus-30, corpus-31, corpus-32, corpus-33, corpus-35, corpus-36, corpus-37, corpus-38, corpus-40, corpus-49, corpus-51, corpus-57, corpus-62, corpus-68, corpus-69, corpus-73, corpus-75, corpus-76, corpus-78, corpus-79, corpus-82, corpus-84, corpus-88, corpus-91, corpus-94, corpus-96, corpus-97, corpus-98, corpus-107, corpus-108, corpus-109, corpus-112, corpus-113, corpus-114, corpus-127, corpus-129, corpus-130, corpus-142, corpus-143, corpus-144, corpus-145, corpus-147, corpus-148, corpus-153, corpus-156, corpus-157, corpus-164, corpus-165, corpus-168, corpus-170, seeded-product-7, seeded-product-21, seeded-product-33, seeded-product-44, seeded-product-46, seeded-product-52, seeded-product-56, seeded-large-0, seeded-large-1, seeded-large-2, seeded-large-3, seeded-large-4, seeded-large-5, seeded-large-7, seeded-large-10, seeded-large-11, seeded-large-14, seeded-large-15, seeded-large-16, seeded-large-17, seeded-large-18.

**Complex disks in root arithmetic** (the same roots, re-certified): corpus-68, corpus-78, corpus-79, corpus-97, seeded-product-44, seeded-large-17.
