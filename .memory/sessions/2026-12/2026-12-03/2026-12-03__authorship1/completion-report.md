# Completion report: AUTHORSHIP1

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
- Gate label: backend (repository metadata and documents; no product code)

## Outcome

- **The problem:** nothing in the repository stated who REZANOVA's author is or who owns its names, so anyone could claim it.
- **The source:** Gemini's handoff `authorship_attribution_brand_protection_execution_handoff.md`, reviewed against the repository before use.
  - Five of the eight crates it named do not exist.
  - MIT has no automatic termination clause.
  - `cargo package` checks wait while the workspace is `publish = false`.
- **Changes:**
  - **`LICENSE`:** "Copyright (c) 2026 Ahmed Faisal Alnasser". The MIT text itself is untouched.
  - **`TRADEMARK.md`:** the code is MIT; the names belong to the author: REZANOVA CAS (the official name), REZANOVA, REZANOVA CALCWIZ and REZANOVA WORKBENCH, with the logos and `rezanova-cas.com`. Forks need another name.
  - **`CITATION.cff`:** GitHub's "Cite this repository". The author is Ahmed Faisal Alnasser; the summary credits his architecture, rules and algorithms, and Claude and Codex as AI co-authors.
  - **README:** a new "Authorship" section, in the owner's voice, listing his engineering decisions, then "License and trademarks".
  - **Metadata:** author, repository and homepage in `crates/Cargo.toml`, inherited by the five crates. `package.json` gains author, homepage and repository. `src-tauri/Cargo.toml` changed from "Codex and Ahmed" and the old `Cacluator` URL.
  - **Headers:** SPDX license and copyright lines atop each crate's `lib.rs`.
  - **Checklist:** `docs/release/provenance-checklist.md`.
- **Commits** are authored in the owner's name with Claude as co-author, including the three unpublished PORT1 commits.

## Handoff

- **REZANOVA CLASSWIZ:** waits for the owner's confirmation, because ClassWiz is a Casio trademark.
- **The owner's steps:** SSH commit signing, GitHub's About link and organization name, Software Heritage, Zenodo, the domain lock, package scopes, and SAIP.
- **When `rezanova-integration` lands** (PORT1), it inherits the same metadata and gets the header.
- **The website footer** could carry the same notice, as a separate step.
