# PORT2 G5a: the contract, records and parity for exponential results (results)

Built on 2026-12-04 in the durable worktree `~/.cache/rezanova-worktrees/port2`. By the owner's decision, G5a is committed once verified, without a separate report. G5b (the widened corpus, budgets, timings and the parity report) follows and is reported.

## What G5a contains

- **The TypeScript record adapter (`rust-records.ts`), boundary code as in PORT1:**
  - **`exponentialResultRecord`** for an exponential antiderivative or a non-elementary result:
    - the variable, g and the integrand;
    - the exponential basis and the restrictions over it;
    - the field part and terms, or the obstruction;
    - the conditions.
  - **Rational answers whose exponentials cancel** keep PORT1's record, with the basis and their restrictions over it.
  - **`projectResultRecord`** rebuilds `exponentialDecisionResultWithin`'s documents with today's tree builders. It constructs no kernel decision and runs no check.
- **The shared referee (`tools/integration-port/referee.ts`):** one function in New Integration's own order (lower, normalize, produce, check, project) for both corpora. `records.ts` (rational) and `records-exp.ts` (new, exponential) are thin wrappers.
- **Rust's contract:**
  - **`contract/exp.rs`:** problems with exponential atoms go through `normalize_exponential` and `construct_execution_input`:
    - **cancelling exponentials:** PORT1's rational decision, and its record with the restrictions over the basis;
    - **an answer:** `exp_candidate`, `certify_exponential`, `readable_exponential`, proof kind 2;
    - **a non-elementary result:** `certify_nonelementary`, the readable conditions, proof kinds 3 or 4;
    - **independent families:** `unsupported`.
  - **`replay_rational`** reads a problem whose exponentials cancel through the exponential normalization, so those proofs replay too.
- **Parity tooling:**
  - `tests/records.rs` replays both record files through one routine, with the digests and counts pinned (`exp-` keys for the exponential corpus);
  - `wasm-parity.mjs` does the same in both WebAssembly builds.

## Results

- **The round trip:** on the 89-case exponential corpus, all 83 records (54 answers, 3 of them rational after the exponentials cancel, and 29 non-elementary results) project back into today's schema-7 documents byte for byte. 2 cases are unsupported, 1 is an error (invalid input), and the lowering rejects 3.
- **Parity:** all 86 exponential records are identical to TypeScript's, natively with 64-bit and 32-bit digits (digest `05ea347cdf3fe53b`). The WebAssembly builds replay them in the Rust core suite.
- **PORT1's corpus:** its 2 exponential cases were `unsupported` before PORT2. Rust now answers them, identically to the referee: ∫eˣ dx as an exponential antiderivative, and ∫(eˣ/eˣ)·(1/x) dx as a rational answer with restrictions over the basis.
  - Every other record is byte-identical.
  - The counts are unchanged: 178 problems, 175 identical, 3 better.
  - The digest is re-pinned (`dc7336aa64eb2806`), because those 2 results changed.
- **Proofs:** every exponential result's proof replays against its own problem: 3 of kind 1 (cancelling), 51 of kind 2, 24 of kind 3, 5 of kind 4.
- **Typed outcomes:**
  - an exponential atom solves;
  - independent families are `unsupported`;
  - tiny budgets stop with a typed `resource-limit` at every size tried.
