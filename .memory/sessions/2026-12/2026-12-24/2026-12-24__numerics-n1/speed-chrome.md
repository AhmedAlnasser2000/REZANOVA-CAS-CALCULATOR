# Speed of the exact numbers in Chrome

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

2026-12-24, Chromium 159, the session's container (4 cores), the release settings and allocator of the app. `Dyadic` with a `Budget` against the same operation on `BigInt`. Each ratio is the median of paired rounds: `BigInt`, ours, `BigInt`, and only rounds whose two `BigInt` times agree. The container is noisy; the middle half of the rounds often spans 0.1 to 0.3. Before timing, the program checks that both ways give the same numbers.

| | Target | Measured | |
|---|---|---|---|
| Products from 1,000 to 120,000 bits | at most 1.10 | 0.99 to 1.07 | met |
| Sums, different exponents, from 512 bits | at most 1.25 | 0.94 to 1.14 | met |
| The same, 256 bits | at most 1.25 | 1.08 to 1.27 | at the limit, within the noise |
| The same, 53 and 128 bits | at most 1.25 | 1.09 to 1.34 | **missed in places** |
| Sums, equal exponents, from 256 bits | at most 2.5 | 2.0 to 2.4 | met |
| The same, 128 bits | at most 2.5 | 2.35 SIMD, 2.74 plain | **missed in the plain build** |
| The same, 53 bits | at most 2.5 | 4.34 SIMD, 4.50 plain | **missed** |

- **Where the 53-bit time goes:** the sum is 1, the price about 0.55, and the shift back to the shortest form about 2.7. Bigint's right shift goes through a digit list even for a number that fits in one machine word.
- **What would help:** a direct path in bigint. In a private copy it brought 4.50 down to 1.76 (`bigint-request-short-shifts.md`).
- **In absolute terms** a 53-bit sum with equal exponents takes about 45 to 80 ns, and a 53-bit product about 70 to 150 ns.
- The figures join two runs: one over all sizes with up to 41 rounds, and one with up to 150 rounds for products to 8,000 bits and sums to 256 bits. Where both exist for products, the longer run counts: at 8,000 bits (SIMD) 12 rounds gave 1.13, and 150 rounds gave 1.01.
