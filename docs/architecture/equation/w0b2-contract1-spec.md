# W0B-2 CONTRACT1: Equation's answer stores its problem

Date: 2026-12-07. Status: **built (§6), waiting on the user's merge.** It is part of the [Phase 2 roadmap](equation-phase2-roadmap.md)'s Wave 0. The [math input language specification](../input/math-input-language-spec.md) §11 calls for it: "a `problemContext` with the canonical declarations, the bound symbols with their origins, and the binding notes recorded at solve time, for exact replay. This is a contract extension, approved when built."

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## 1. Decisions (user, 2026-12-07)

| Topic | Decision |
| --- | --- |
| Scope | **Store and prove; History later.** W0B-2 proves that reading the stored problem back rebuilds exactly the same bound problem. History using it is the H gate after Wave 0. This replaces the roadmap's exit test "History replay is exact". |
| Where | **In the result document:** an optional `problem` part inside Equation's answer. The document stays schema 7, under the strict validator. |
| What | **Rows plus a binding record:** the rows exactly as written (meanings are inside the tokens and the constant rows), Solve for as chosen, the limits, and a compact record of what the binder made of them (each name with its kind and origin, and the binding notes). |
| Binder changes | **Record the binder's version; History decides** what replay does when a later binder reads the same rows differently. |

## 2. Findings that shaped the plan

- **Nothing to migrate.** Equation stores its results nowhere today: it writes nothing to History, and its drafts keep only the rows.
- **The page builds the request** with the settled reading at hand (`useNewEquationRuntime.ts`). The solver's service projects the document (`service.ts`, `projectEquationOutcome`), and the page validates it (`runtime.ts`).
- **The Equation part's validator** (`checkEquationPrimary`) takes exact keys.
- **The document's limits** are 10,000 nodes and 640 KB.
- **The binder module is generated at build time** and is not in git. Its identity must therefore come from the module itself.

## 3. The stored problem

An optional part of the Equation answer (`CanonicalEquationPrimary.problem`):

| Field | What it holds |
| --- | --- |
| `contract`, `version` | `rezanova-equation/problem`, 1 |
| `binder` | `{ contract: 'rezanova-input/bound-problem', version: 2, build }`: the binder module's build identity (§4) |
| `rows` | The page's rows as sent: math rows and declaration rows, meanings inside them |
| `solveFor` | Solve for as chosen; `null` means automatic. The resolved list stays in the answer's `targets` |
| `limits` | `{ work, allocation }` |
| `symbols` | Each bound name: `key`, `display`, `kind` and `origin` exactly as the bound-problem contract v2 writes them, and `target` |
| `notes` | The binder's readings: `rule`, `row` and `text` (marked maths) |

- **Left out:**
  - Real/Complex and the resolved targets, which the answer already has;
  - the bound trees and their positions, which the rows rebuild;
  - guards, which come from the declaration rows.
- **The page builds the record, and the solver copies it.** The record travels in the request, and the solver puts it in the document unchanged. The Rust engine (W0C) does the same, so the port needs no binder.
- **Error documents have no Equation part,** so they store no problem. **Previews are never stored,** so they carry none.
- **A record over its size budget** is left out with a document warning, and the answer is kept.

## 4. The binder's build identity

- `crates/rezanova-input-wasm/build.rs` hashes the binder's sources (FNV-1a 64, line endings as LF) into the module.
- `ri_build()` returns `rezanova-input <crate version> fnv1a64:<hex>`.
- The same sources give the same identity on every machine, and any change to them gives a new one.

## 5. Evidence

- **The round trip** runs over every corpus row, the page's examples, the W0B-1 fixtures and the binder's sweep cases:
  1. build the record;
  2. store it in a document, serialise it and read it back;
  3. validate it;
  4. read the rows again with the binder;
  5. require the same record.
- **Through the solver:** the document carries the request's record unchanged, for an answer, an empty set, an "incomplete" and a stop.
- **Through the page's runtime:** the stored rows, `solveFor` (automatic and chosen) and the limits.
- **Contract tests:** the validator accepts the new part and refuses each malformed one.
- **Mutation checks** for the riskiest code; Playwright as a regression check (nothing on the page changes).

## 6. Results (2026-12-07)

- **Built** as §3 and §4 say, in five commits.
- **The build identity:**
  - `crates/rezanova-input-wasm/fingerprint.rs` hashes the Rust files and manifests of the input, wasm and bigint crates, and `build.rs` includes it;
  - `ri_build()` gives, for example, `rezanova-input 0.1.0 fnv1a64:7ad0ae5e6d88c4a7`;
  - every reading carries the identity of the module that read it;
  - `tools/input-wasm-check.mjs` recomputes the hash from today's sources. A module built before a one-line source change fails it (checked).
- **The contract:**
  - `primary.problem` is optional, and documents stay schema 7;
  - `checkEquationProblem` reuses the input language's own row, kind and origin checks (the row check moved from Equation's types into the language contract);
  - the notes' marked maths is checked by a TypeScript twin of the binder's `well_formed`;
  - keys are checked as exact sets, as the rest of the validator does, not in a fixed order.
- **The record:**
  - the page builds it from the settled reading and sends it in the request;
  - the request check refuses a record that does not store the request's own rows;
  - the solver copies it into the answer (`withStoredProblem`). A record that would take the document over its size limits is left out, the answer keeps a warning, and a malformed one throws.
- **What a name's key is:** the binder's own key, which is not always the letter. A constant's key is its meaning (`#elementary-charge`, displayed `q`) and a built-in's is `#fn:log`, so a stored problem keeps both `key` and `display`.
- **Measured:**
  - the round trip holds for all 1,540 corpus rows as one-row problems, and for multi-row problems with every keyword, constants with meanings, readings and empty rows, under automatic and chosen Solve for;
  - the largest corpus record is under 16 KB and 100 names, against the document's 640 KB.
- **Through the solver and the page:**
  - the record is kept for an answer, an empty set, an incomplete one and a stop;
  - the runtime sends the draft's rows, `null` or the chosen list, and the limits, and the answer's document stores the record unchanged.
- **Mutation checks, each caught:**
  - an origin cut down to its kind;
  - the validator accepting an extra key;
  - the solver not copying the record;
  - Solve for stored as the resolved list;
  - the comparison ignoring the notes;
  - the build identity skipping a source tree.
- **Unchanged:**
  - seam 1 (0 unexplained);
  - the page (Playwright regression, 15 of 15);
  - WebKitGTK (a solve verifies).

