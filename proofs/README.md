# Proofs

Machine-checked proofs about our Rust code, for our own checking and records. **Nothing here ships, and nothing in `src/`, `crates/` or `src-tauri/` may refer to this folder** (`tools/proof-boundary-core.mjs` checks it). The outside tools (Lean, Mathlib, Aeneas) are downloaded into a cache folder outside the repository and are never saved here.

| In `numerics/` | What it is |
|---|---|
| `Proofs/` | Our proofs, written by us |
| `door/` | A helper crate with one function for each method of `rezanova-bigint` that a proof is about: the tool cannot start from another crate's methods. Never built with our code |
| `Generated/` | Our Rust, translated to Lean by Aeneas. Never edited by hand |
| `Proved.lean`, `proved.txt` | Which theorem is about which function, and everything it assumes |
| `ASSUMPTIONS.md` | The assumptions in plain words |
| `tools.json`, `lean-toolchain`, `lake-manifest.json` | The exact versions of the outside tools |

## Use

```
node tools/proofs-check.mjs            # the check, on Linux x86-64; the first run downloads the tools
node tools/proofs-check.mjs --update   # after a change to the Rust: translate again, then read the difference
node tools/proofs-check.mjs --faults   # plant one mistake for each promise; each must be caught
```

- **A new public function** of `rezanova-numerics` needs a theorem in `Proofs/` and a `#proved` line in `Proved.lean`.
- **A changed function** needs `--update`, and usually a repair of its proof.
- **A 32-bit file** (`Mul32.lean`, `Words32.lean`) is the 64-bit file with 64 for 128 and 32 for 64. Change both together.
