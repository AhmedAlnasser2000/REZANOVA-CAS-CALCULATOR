# Height repair — user intent and future deployment

## Attribution

- primary_agent: codex
- primary_agent_model: gpt-6
- primary_agent_family: sol
- recorded_by_agent: codex
- recorded_by_agent_model: gpt-6
- recorded_by_agent_family: sol
- verified_by_agent: codex
- verified_by_agent_model: gpt-6
- verified_by_agent_family: sol
- attribution_basis: live

## User clarification — 2026-10-15

- Optimize TypeScript now so practical and demanding cases, including deeper towers, execute efficiently. Retain exact complete procedures, independent replay and charged resource stops for extreme cases. Removing eight does not promise every finite tower succeeds.
- Finish Integration and other workspace reconstruction before the intended Rust migration. Target native Rust computation through Tauri on desktop and Rust compiled to WebAssembly for the browser. Tauri's desktop frontend is itself a WebView; WebAssembly is not confined to browsers or a wholesale replacement for the JavaScript UI.
- This is planning documentation only (backend boundary); no implementation gate is activated, no migration architecture/ABI/dependency is approved and no staging/commit/push occurs. Mixed decisions and broader adoption retain their separate reviewed plans.
- Official grounding: https://v2.tauri.app/concept/process-model/ ; https://v2.tauri.app/concept/inter-process-communication/ ; https://wasm-bindgen.github.io/wasm-bindgen/ ; https://developer.mozilla.org/en-US/docs/WebAssembly/Guides/Concepts .
