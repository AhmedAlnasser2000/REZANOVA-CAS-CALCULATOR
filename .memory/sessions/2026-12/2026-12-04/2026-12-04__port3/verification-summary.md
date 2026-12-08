# Verification summary — PORT3

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

## G0

- **Read-only:** the coverage runs touched no tracked file; the scripts and coverage data stay in `.task_tmp/port3-g0/`.
- **The measured run:** 46 test files, 594 tests pass (154 s); each file was also run on its own, and all pass.
- **Records:** `npm run test:memory-protocol` passes.

## G1a

- **Unit tests:** 17 new tests in `modular`, `sparse` and `mv_factor` (laws, edge cases and failures; rational reconstruction checked against an exhaustive search for every residue modulo 2 to 160).
- **Parity:** `tests/vectors_factor_g1.rs` replays the 325 TypeScript vectors byte for byte; the WebAssembly harness replays them as kind 6.
- **Suite:** `npm run test:rust-core` passes: format, clippy (64- and 32-bit digits, both WebAssembly targets), the tests at both digit sizes, and both WebAssembly builds; each replays all six vector files, `factor-g1.tsv` with 325 vectors.
- **Other checks:** `npm run test:file-sizes`, `npm run test:memory-protocol` and `npx tsc -b` pass.

## G1b

- **Unit tests:** 92 in the crate's library, 33 of them in G1's modules (series, Lecerf's bivariate and multivariate recombinations and verifiers, the line reduction, the certified univariate factorization with Zassenhaus and the knapsack lattice, integral LLL, the order replay and `verify_factored`), including tampered lifts, wrong factor counts, coarser claims, (x + y + z)^4 + 1 and the Swinnerton-Dyer octic with eight linear factors (12 modular factors).
- **Parity:** `tests/vectors_factor_g1.rs` replays 453 vectors byte for byte: the 325 of G1a, 113 factor orders (every polynomial PORT3's kernel tests factor, captured by a reverted hook; seeded products; stress cases) and 15 products where TypeScript stops, which Rust factors with a certificate that verifies. TypeScript's heavy cases ran under the owner's 3-minute ceiling; none reached it.
- **Timings (release, best of 5):** PORT3's 97 calls 83.2 ms in TypeScript, 4.8 ms in Rust (17×); 75 one-variable products 19×; 14 three-variable products 2.8× (each 1.5× to 6×); the 15 TypeScript stops take Rust 359 ms in all.
- **Stress timings:** the 5 stress cases take 97.5 ms in TypeScript and 13.3 ms in Rust (7.3×); (x + y + z)^4 + 1 is certified from the line alone (0.11 ms against 10.1 ms).
- **Suite:** `npm run test:rust-core` passes: format, clippy at both digit sizes and both WebAssembly targets, the tests at both digit sizes, and both WebAssembly builds, each replaying `factor-g1.tsv`'s 453 vectors. `npm run test:file-sizes`, `npm run test:memory-protocol` and `npx tsc -b` pass.

## G2a

- **Unit tests:** 100 in the crate's library. G2a adds 8 and changes 1:
  - integer roots: positive roots in ascending order, agreement with evaluation on 60 seeded polynomials, tampered evidence refused;
  - the resonance branch: y′ + y/x = 1 gives x/2 with homogeneous 1/x; a = b = 3/x gives U = x³; a = −2/x has no roots;
  - the rational factorization in TypeScript's order;
  - limited integration, the parametric RDE and the logarithmic relations, each with its checker.
- **Parity:** `tests/vectors_g2a.rs` replays 406 vectors byte for byte:
  - by operation: 56 integer roots, 44 factorizations, 45 RDEs, 66 limited integrations, 130 parametric RDEs and 65 relation sets;
  - by source: the 246 distinct inputs PORT3's kernel tests pass (911 calls, captured by reverted hooks) and 160 seeded ones.

  The WebAssembly harness replays them as kind 7; its unknown-kind example moved to 8.
- **PORT1 and PORT2 unchanged:** the first full run caught a metering change.
  - The rational and exponential corpora still matched TypeScript record by record, but their pinned digests over the full results moved. Those results carry work and allocation, and the RDE bound had started computing A's Hasse derivatives on every call.
  - Those derivatives are now computed only when a resonance occurs, and both digests match their pinned values again.
- **Suite:** `npm run test:rust-core` passes: format, clippy at both digit sizes and both WebAssembly targets, the tests at both digit sizes, and both WebAssembly builds, each replaying all seven vector files.
- **Other checks:** `npm run test:file-sizes`, `npm run test:memory-protocol` and `npx tsc -b` pass.

## G2b

- **Unit tests:** 110 in the crate's library. G2b adds 10:
  - the logarithmic admission: witnesses and rules, refusals, derivatives of powers of log x, tampered admissions refused;
  - the polynomial part: log x, log x / x and x·(log x)² integrate, the dilogarithm is the obstruction, tampered reductions refused, non-polynomials and exponentials refused;
  - the decision: log x, log x / x, 1/(x·log x) and 1/x elementary, li(x) and the dilogarithm non-elementary, tampered candidates refused.
- **Parity:** `tests/vectors_g2b.rs` replays 295 vectors byte for byte:
  - 20 admissions (2 refusals, 2 invalid inputs) and 275 decisions (209 elementary, 45 nonconstant residues, 21 polynomial coefficients);
  - by source: 37 distinct inputs PORT3's kernel tests pass (237 calls, captured by reverted hooks), structured families over 12 arguments, 60 seeded cases.

  A tampered vector is caught. The WebAssembly harness replays them as kind 8; its unknown-kind example moved to 9.
- **The ceiling:** every TypeScript case ran in its own process under the owner's 3-minute ceiling. None reached it; the slowest took 116 s.
- **PORT1 and PORT2 unchanged** after the generalization and the renames: their vectors, records and pinned digests match.
- **Timings (release, best of 5 or one run past 2 s, decision and check):**
  - all 275 decisions: 542 s in TypeScript against 0.94 s in Rust (578×);
  - the 29 captured decisions: 96×;
  - per case from 9× to 4,914×, with a median of 116×.
- **Suite:** `npm run test:rust-core` passes: format, clippy at both digit sizes and both WebAssembly targets, the tests at both digit sizes, and both WebAssembly builds, each replaying all eight vector files.
- **Other checks:** `npm run test:file-sizes`, `npm run test:memory-protocol` and `npx tsc -b` pass.

## G3a

- **Unit tests:** 123 in the crate's library. G3a adds 13:
  - `zmv`: arithmetic and exact division, monomial and integer contents, agreement with `mv_gcd` on 100 seeded products in one to four variables, and a 40-variable GCD without native recursion;
  - `tower`: canonical forms, views and text, agreement with PORT2's field at height 2, derivatives on log and exp towers, and a 40-level logarithm chain;
  - `coefficients`: a unique, an inconsistent and a one-dimensional solution set;
  - `tower_factor`: a factorization with multiplicities, zero and constants;
  - `restrictions`: order and paths, 2^32 represented occurrences verified without expansion, and rejections.
- **Parity:** `tests/vectors_g3a.rs` replays 9,005 vectors byte for byte (4,013 products, 3,659 sums, 754 GCDs, 290 derivatives, 259 coefficient systems, 30 factorizations), from every such tower operation PORT3's 46 kernel test files perform and 24 structured towers up to height 20.
  - The WebAssembly harness replays them as kind 9; its unknown-kind example moved to 10.
  - The vectors carry their own inputs (owner's choice), and regenerating them from those inputs gives a byte-identical file.
  - Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it.
- **Found while exporting:**
  - TypeScript's multivariate GCD over Q outgrows the kernel tests' integer bound while flattening a degree-14/12 fraction, in the exporter's normalization, not the kernel's sum. The exporter's own context allows larger integers.
  - Systems with no unknowns print their rows as empty text, so the runner and the harness read one empty row per right-hand side.
- **Timings:** 422× faster than TypeScript over all 9,005 operations (22.3 s against 53 ms); from 31× (factorizations) to 3,040× (derivatives).
- **Suite:** `npm run test:rust-core` passes: format, clippy at both digit sizes and both WebAssembly targets, the tests at both digit sizes, and both WebAssembly builds, each replaying all ten vector files. PORT1's and PORT2's records and pinned digests are unchanged.
- **Other checks:** `npm run test:file-sizes`, `npm run test:memory-protocol` and `npx tsc -b` pass.

## G3b1

- **Unit tests:** 138 in the crate's library. G3b1 adds 15:
  - `compact`: agreement with the reduced-echelon solver on 300 seeded systems (rank-deficient, consistent and inconsistent), a 5×5 block with 60-bit entries, tampered proofs rejected, a block singular modulo 2^31 − 1 inverted through the fallback primes, a huge count of unknowns refused or stopped without overflow, and empty and zero systems;
  - `tower_field`: rationals at height 0, views and values, and division and the extended Euclidean algorithm over Q(x)[t];
  - `tower_poles`: signed integer roots over a tower field, a simple pole at log x with and without positive resonance, and constants level by level;
  - `conditions`: every coefficient path and the construction's conditions in TypeScript's order, and a zero logarithm argument refused;
  - `tower_relations`: relations at both levels, radical and non-members, the exponential generator, resonance by ratio and by relations, and a tampered relation refused.
- **Parity:** `tests/vectors_g3b1.rs` replays 757 vectors byte for byte (195 compact systems, 45 pole resonances, 44 constants, 360 condition lists, 51 relation sets, 33 memberships, 29 resonances), from 928 distinct calls in PORT3's 46 kernel test files and 198 generated cases.
  - The WebAssembly harness replays them as kind 10; its unknown-kind example moved to 11.
  - The vectors carry their own inputs, and regenerating them from those inputs gives a byte-identical file. TypeScript re-admits each certified tower by its own admission.
  - Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it.
- **Found while exporting:**
  - One captured call (a test of a mismatched request) was refused before its inputs could be rebuilt; it carries no inputs and is left out.
  - Some tests build a degenerate level with t′ = 0; the harness reads an empty rule as that.
  - TypeScript prints a system without unknowns as empty rows; the harness reads them as such.
  - One captured system declares 2^53 − 1 unknowns (a test of invalid sizes). On wasm32 that count exceeds `usize`, so the harness clamps it; the kernel refuses it as TypeScript does, and its allocation charge now saturates instead of overflowing.
- **Timings:** 73× faster than TypeScript over the 755 calls that succeed (16.2 s against 0.22 s); from 4.7× (conditions, whose nested paths the flat tower rebuilds) to 88× (compact systems, with Dixon's prime 2^31 − 1, the owner's choice; 25× from TypeScript's prime 2).
- **Suite:** `npm run test:rust-core` passes: format, clippy at both digit sizes and both WebAssembly targets, the tests at both digit sizes, and both WebAssembly builds, each replaying all eleven vector files (757 for G3b1). PORT1's and PORT2's records and pinned digests are unchanged.
- **Other checks:** `npm run test:file-sizes`, `npm run test:memory-protocol` and `npx tsc -b` pass.

## G3b2a

- **Unit tests:** 142 in the crate's library. G3b2a adds 4 (`tower_rde`): the gauge removes a positive resonance; the universal denominator at a normal pole and at the special pole of an exponential level; the polynomial equation is the cleared equation (A·P′ + B·P = common·U²·(y′ + a·y), checked by derivation in the tower); the family maps and the paired identity, with a wrong pair refused.
- **Parity:** `tests/vectors_g3b2a.rs` replays 356 vectors byte for byte (119 weak normalizations, 121 universal denominators, 116 polynomial equations), from every such call in PORT3's 46 kernel test files and 51 generated reductions.
  - The WebAssembly harness replays them as kind 11; its unknown-kind example moved to 12.
  - The vectors carry their own inputs, and regenerating them from those inputs gives a byte-identical file.
  - Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it.
- **Timings:** 39× faster than TypeScript (697 ms against 18 ms); 59× on normalizations, 36× on denominators, 32× on equations.
- **Fixed on the way:** `npm run lint` covers `tools/`, and G3a's `tower-cases.ts` carried a `prefer-const` error (`let` for two bindings never reassigned); fixed here. The suite's clippy step also caught four `cloned_ref_to_slice_refs` findings in the new tests, which a colored local run had hidden; local clippy now runs with `--color never`.

## G3b2b

- **Unit tests:** 145 in the crate's library. G3b2b adds 3 (`tower_rde_solve`): limited integration finding ∫ log(x)/x, refusing 1/(x·log x) in Q(x)(log x) and finding it one level up, and cancelling it with itself as generator; y′ + y = e^x, the homogeneous y′ − y = 0 and ∫ e^x by both solvers, the compact family and conditions equal to the reduced-echelon ones; a degree bound and polynomial solutions each solving its equation.
- **Parity:** `tests/vectors_g3b2b.rs` replays 584 vectors byte for byte (100 degree bounds, 99 polynomial solutions, 186 homogeneous families, 88 parametric families, 60 limited integrations, 26 compact parametric families, 25 compact limited integrations), from every such call in PORT3's 46 kernel test files and 60 generated families.
  - The WebAssembly harness replays them as kind 12; its unknown-kind example moved to 13.
  - The vectors carry their own inputs, and regenerating them from those inputs gives a byte-identical file.
  - Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it.
- **Timings:** 157× faster than TypeScript (35.6 s against 0.23 s); from 35× (compact limited integration) to 295× (parametric families).

## G3c

- **Unit tests:** 147 in the crate's library. G3c adds 2 (`tower_admission`): recursive admission admitting t′ = 1/x and e^x and finding the invariants of ∫ 2x (x²) and t′/t = 1/x (x), log log x admitted over G2b's first-level log x and its tower re-checked; the structure theorem's dependent log(x²) (2·log x) and e^(log x), e^x admitted over log x and re-checked, a primitive level refused by the structure theorem, and a tampered tower refused by `check`.
- **Parity:** `tests/vectors_g3c.rs` replays 80 vectors byte for byte (58 recursive and 22 structured admissions: 58 admitted, 21 dependent with additive and multiplicative invariants, log 0 refused), from every admission in PORT3's 46 kernel test files and 35 generated ones; each parent tower is rebuilt by Rust's own admissions.
  - The WebAssembly harness replays them as kind 13; its unknown-kind example moved to 14.
  - The vectors carry their own inputs, and regenerating them from those inputs gives a byte-identical file; G3b2a's and G3b2b's files still regenerate byte for byte with the extended runner.
  - Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it.
- **Timings:** 29× faster than TypeScript (522 ms against 18 ms) on both routes.

## G4a

- **Unit tests:** 154 in the crate's library. G4a adds 7: a tower level as a differential field (views, derivation and arithmetic agree with the flat tower's; level 1 is Q(x) over Q); the residues of 1/(x·log x) (constant) and 1/log x (nonconstant) with the log term's derivative; the polynomial reductions of log(x)/x, log x and log(x)/(x(x+1)) (failure); the Laurent reductions of x·e^x + e^(−x) + 3 and e^x/x (failure); the bridge commuting with derivation; the conditions' four categories by path; and the hyperexponential decision (∫ x·e^x, e^x/x, ∫ 2x·e^(x²), a constant exponent).
- **The generalization:** `first_residue` and `first_primitive` take the base field as a parameter; every crate test, PORT1's and PORT2's pinned record digests included, passes unchanged.
- **Parity:** `tests/vectors_g4a.rs` replays 213 vectors byte for byte (14 residues, 26 polynomial and 31 Laurent reductions, 78 condition sets, 31 bridges, 33 hyperexponential decisions), from every such call in PORT3's 46 kernel test files and 18 generated cases; each tower is rebuilt by its levels' admission routes.
  - The WebAssembly harness replays them as kind 14; its unknown-kind example moved to 15.
  - The vectors carry their own inputs, and regenerating them from those inputs gives a byte-identical file.
  - Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it. One captured call over a mismatched owner carries no inputs and is left out.
- **Timings:** 46× faster than TypeScript over the 206 decided calls (1.50 s against 32 ms); conditions gain least (2.3×).

## G4b

- **Unit tests:** 157 in the crate's library. G4b adds 3 (`tower_decision`): log(x)/x, log x and 1/(x·log x) elementary and 1/log x not (normal residue); x·e^x elementary, e^x/x not (exponential component), e^(x²) not, and 1/log x under e^x not because its remainder below is not (parent decision); a tower with a level given by its integrand refused as unsupported.
- **Parity:** `tests/vectors_g4b.rs` replays 89 decisions byte for byte (kind, stage, obstruction, every level's outcome, the antiderivative and the conditions), from every decision in PORT3's 46 kernel test files and 18 generated integrals; 66 elementary and 23 not, all four obstructions at both kinds of level, heights 1 to 8.
  - The WebAssembly harness replays them as kind 15; its unknown-kind example moved to 16.
  - The vectors carry their own inputs, and regenerating them (and G4a's) gives byte-identical files.
  - Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it.
- **Timings:** TypeScript's producer 10.4 s and its full decision with the verifier 21.7 s, against Rust's 67 ms (154× and 322×).

## G5a

- **Unit tests:** every new verifier passes with producers forbidden and refuses tampered evidence: derivatives by dual numbers on a four-level mixed tower; poles, constants and valuations; tower and rational factorizations (a reducible "factor" refused); the Q(x) relations, parametric RDE (with a resonance) and limited integration; relations on a three-level tower; the reductions; the recursive RDE (exact and compact, logarithmic, exponential, two-level), tampered deep inside; admissions and `CertifiedTower::verify` (while `check` refuses in replay mode).
- **Parity:** `tests/vectors_g5a.rs` replays 1,222 evidence vectors byte for byte on every input of the G3 vectors (45 poles, 44 constants, 51 relations, 33 memberships, 29 resonances, 119 normalizations, 121 denominators, 116 equations, 100 degree bounds, 99 polynomial solutions, 186 homogeneous, 88 parametric and 26 compact parametric families, 60 limited and 25 compact limited integrations, 58 recursive and 22 structured admissions), and each piece passes Rust's verifier with producers forbidden.
  - The WebAssembly harness replays them as kind 16; its unknown-kind example moved to 17.
  - Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it.
- **Unchanged:** every earlier vector file (G1–G4b), PORT1's and PORT2's pinned digests.

## G5b

- **Unit tests:** the decision verifier on every outcome (rational, logarithmic and exponential elementary answers, a normal residue, an exponential component, a parent decision, elementary through a parent), with the compact elementary and non-elementary proofs, all with producers forbidden; tampered answers' derivatives, obstructions, residue scalars and witness derivatives, Laurent corrections, dropped levels and inputs refused. The logarithm's verifier on all outcomes (a missing chain and a dilogarithm's coefficient claimed solvable refused); the hyperexponential verifier (a cleared witness and a misplaced certificate refused).
- **Parity:** `tests/vectors_g5b.rs` replays the evidence of g4b.tsv's 89 decisions byte for byte and checks each decision and its compact proof with producers forbidden; it checks the certificates of 301 logarithmic and hyperexponential decisions (g2b.tsv's 275, g4a.tsv's 26 decided) the same way.
  - The WebAssembly harness replays them as kinds 17 and 18; its unknown-kind example moved to 19.
  - Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it.
- **Unchanged:** every earlier vector file (G1–G5a), PORT1's and PORT2's pinned digests.

## G5c

- **Round trips:** every G5a and G5b evidence case (1,222 + 89) is written as a proof tree, encoded, decoded and read back; the evidence read equals the evidence written, and the copy read is what the verifiers check (producers forbidden). The vectors now print the trees, with TypeScript's `*` and condition structure: all byte-identical.
- **Proofs:** 89 tower proofs (66 of kind 5, 23 of kind 6) and 301 logarithmic and hyperexponential proofs (kinds 7–10) export and replay equal, against their problems stated apart, in fresh contexts that refuse producers. `proof/tower/tests.rs`: every byte of a tower proof changed three ways, truncations, extra bytes, another kind's header, another integrand, tower, logarithm or exponential: refused without a panic; replay leaves the context refusing producers; a hyperexponential alias that is not its power of t is refused (the new check).
- **Tampered copies:** `tests/vectors_g5c.rs` compares 14,965 tampers over all 1,310 evidence cases (`tools/integration-port/tamper-g5c.ts`, at most 16 per case, seeded): TypeScript refuses all of them and Rust refuses exactly the same ones; no verdict differs. Every Rust refusal is a verifier's.
- **Timings:** Rust reads and verifies all 1,310 cases in 0.67 s; TypeScript's verifiers, each case in an operation of its own, take 35.9 s (54×); the decisions 0.11 s against 9.1 s.
- **Suite:** `npm run test:rust-core` green (133 test runs); both WebAssembly builds replay g5a.tsv 1,222, g5b.tsv 89 (with the proofs), g5c.tsv 14,965 and the 301 verdicts (kinds 16–19; unknown kind 20); the product module holds no harness code. `test:file-sizes`, `test:memory-protocol`, clippy (`--color never`) and ESLint on the changed tools: clean.
- **Unchanged:** every earlier vector file (G1–G4b) and the answers, PORT1's and PORT2's pinned digests.

## G6

- **Records:** `tests/records_tower.rs` replays `tests/vectors/records-tower.tsv` (209 cases of `tools/integration-port/corpus-tower.json`: G4b's 89, 20 families, 100 seeded towers): 203 records byte-identical with TypeScript's referee (123 elementary, 60 not, 19 refused towers, one error), 6 where TypeScript stops and Rust answers (3 at the 3-minute ceiling, 3 at its 2,048-bit integer limit), none where Rust stops and TypeScript answers. Every one of the 189 answers is exported as a proof and replayed equal.
- **Found and fixed:** the decision refuses a primitive- or hyperexponential-level tower with TypeScript's code, `domain-mismatch` (G4b's unit test updated with it).
- **Budgets:** Rust's largest case uses 0.013% of the work budget and 0.030% of the allocation budget; unchanged.
- **Timings:** on the 183 cases both kernels decide, TypeScript 309.7 s, Rust 0.52 s natively (forming, deciding, verifying); the whole corpus with every proof in 1.6 s (plain WebAssembly) and 1.7 s (SIMD).
- **Suite:** `npm run test:rust-core` green (135 test runs), both digit sizes; both WebAssembly builds replay every vector file (kinds 1–20; unknown kind 21) and keep the rational (175 identical, 3 better) and exponential (108 identical) corpora at parity; the product module holds no harness code. The corpus regenerates byte for byte. `test:memory-protocol`, `test:file-sizes`, clippy (`--color never`) and ESLint on the changed tools: clean.
- **Unchanged:** every earlier vector file, PORT1's and PORT2's pinned digests.
