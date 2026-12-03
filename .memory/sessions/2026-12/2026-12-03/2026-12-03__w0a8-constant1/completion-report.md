# Completion report — W0A-8 CONSTANT1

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

## Outcome

- **Decisions (user, 2026-12-03):**
  - the problem scope writes a `constant` row, built before W0B-1, in one pull request;
  - the meaning slot is typed with suggestions or picked from a ▾ list;
  - the review's option C is adopted, with letter-only exponents for the e-power warning, infinity left out, our ids, and hints for quiet notes;
  - History is deferred.
- **The reader** (`crates/rezanova-input`):
  - `decl.rs`: `Keyword::Constant`, `Decl::Constant`, `Part::Meaning`, `parse_decl_fields`, the canonical text, `ErrorKind::BadConstant`;
  - `bind/constants.rs`: registering the row as another key of the constant's symbol, the declared-meaning reading, one constant under two names, the e-power check and its fixes;
  - `bind/meanings.rs`: conventional symbols, `accepts_constant`, `conventional_for`, `alternatives`, `closest`;
  - `bind/consts.rs`: the menu's problem-scope switch;
  - the rules: `not-a-constant`, `duplicate-constant`, `constant-two-names`, `e-power`, `constant-shadows`, `unusual-symbol`, `declared-meaning`.
- **Contract version 2:**
  - `meaning` on rows and `field: "meaning"`;
  - the `rezanova-input/meanings` document and `ri_meanings()`;
  - the TypeScript decoder with `decodeMeanings`;
  - the WebAssembly check, the seam-1 tool and the prototype at version 2;
  - the pinned corpus digest updated after review (counts unchanged).
- **The package:**
  - `overlay/meaning-search.ts`;
  - `adapter.ts`, its one MathLive internal: the cached element boxes that went stale after a field moved.
- **The prototype:**
  - the meaning slot (`meaning-slot.ts`);
  - the Constants chips;
  - the binder's problem scope;
  - "More constants…";
  - five samples;
  - the private link updated.
- **Records:**
  - the language spec §4, §5, §6, §11 and §15;
  - the checker catalogue;
  - the INPUT1 contract note;
  - the W0A-5 spec's answered choices;
  - the W0A-8 spec and the review outcome;
  - the roadmap;
  - `AGENTS.md` (the adapter);
  - memory;
  - the 5b dossier's commit log.
