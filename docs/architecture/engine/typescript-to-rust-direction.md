# From TypeScript to Rust: the direction

**Status (2026-12-31):** discussed with the owner; no gate is planned or approved. It comes after [TEST-RECORD1](test-record1-roadmap.md).

## 1. What the owner wants

- A campaign that replaces TypeScript with faster, more efficient languages where it matters.
- The app is **desktop first, with web support.**
- **Notebook belongs in Rust,** because large files full of pictures may choke.

## 2. What is left (lines counted at `0bd95fc`)

`src/` holds about 100,000 lines of TypeScript without tests, beside about 342,000 lines of Rust in `crates/`, tests included.

| Part | Lines | Proposal |
| --- | --- | --- |
| Graphing's sampling, evaluation, parsing and analysis | 10,400 | Rust, the kernel's K2 to K7. The app does not use the Rust kernel yet |
| Maths input and keyboard | about 5,000 | Rust with REZ, which also removes MathLive |
| Answer format and display | 6,700 | Rust, after our own format replaces MathJSON |
| Old algebra and calculus helpers | about 3,000 | Out together with Compute Engine, which 16 files outside tests still name |
| Notebook's document work | part of 9,400 | A Rust document core with a thin editor |
| Screens, menus and drawing | about 40,000 | Stay in TypeScript |

- **TypeScript cannot reach zero.** The desktop app is a web view (Tauri) with the same screens as the web, and WebAssembly reaches the page through JavaScript.
- **Rust is the one language to add to.** C++, Go, Mojo and Blood are not proposed. A fully native desktop interface would mean building every screen twice.

## 3. Two findings

- **The desktop app still runs the engines as WebAssembly.** `src-tauri/Cargo.toml` depends on none of our crates. A native engine on the desktop was always planned for later (E7 in the [Equation roadmap](../equation/equation-reconstruction-roadmap.md)). It is the agent's first proposal after TEST-RECORD1.
- **Notebook's slowness would not come from the language alone.** No code was found that leaves out pages that are not visible, and several steps copy the whole document. On the desktop, saving and pictures are already in Rust. A very large notebook has not been measured.

## 4. The agent's proposed order, not decided

1. Measure start-up, download size, memory and the slowest actions.
2. The native engines on the desktop.
3. Graphing's calculations.
4. Notebook: measure, then visible pages only, then the Rust core.
5. Compute Engine out; REZ; the answer format and display.
6. Measure again, before touching any screen.

## 5. Languages looked at

- **Blood** (Anomaly, public since 2026-12-22; its documents read, not run): early pre-alpha, no backward compatibility before 1.0, and its security page says the ownership checker still accepts some unsafe programs. Our proofs (Lean 4 with Aeneas) work on Rust. Looked at again at its 1.0.
- **Mojo** (Modular): made for AI on graphics cards. No sign of a WebAssembly target was found, and Windows needs WSL. Not for REZANOVA.
- **The graphics card** may draw or guess, and never decides an answer. Several processor cores come first, at SLOWRUNS1.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live
