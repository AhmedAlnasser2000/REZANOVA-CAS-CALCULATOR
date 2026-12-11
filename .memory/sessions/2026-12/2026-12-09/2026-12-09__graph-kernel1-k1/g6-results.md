# G6 results — the WebAssembly boundary

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## What exists now

`crates/rezanova-graph-wasm`: the module the app will load at K6. A caller loads a tape, gets a handle, and sends batches of boxes with the parameters' values; each answer holds, per box, the enclosure, its decoration and flag, and on request the handle of a shortened tape.

| Capability | Example |
| --- | --- |
| Load a formula once | the ring's tape gives handle 1; a moving slider never loads it again |
| One call, one batch | five cells and the slider's value in; five enclosures out |
| A moving slider | the same boxes with a = 0.5 instead of 0: the enclosure moves by exactly 0.5 |
| Shortened tapes on request | with the flag, the far cell comes back with handle 2; without it, no tape is made |
| A shortened tape only where it is valid | handle 2 answers cells inside its cell as the full tape does; outside it, or for another slider value, it is refused |
| Lists | x · [0, 0.5, 1] on a cell: a list of three enclosures per box |
| Refusals with reasons | `sin`: "not-yet, instruction 1, part K2"; a batch of the wrong length; a full store |

## Decided with the user (2026-12-10)

- A call makes shortened tapes only when it asks.
- No demonstration page; the first picture is the app's at K6.
- K1b's pull request (#96) was opened before G6, with main merged in first.

## Chosen by the agent, reported with the gate

- **A shortened tape is refused outside its cell too,** not only for other parameter values (stricter than the specification's first text).
- The store holds 16,384 tapes for now; a full store refuses whole calls and evicts nothing.
- A new handle is the lowest free one.
- Parameters are compared bit by bit (−0 is not +0 for a shortened tape).
- The layouts of a batch and of an answer (in the specification and in `store.rs`).

## Evidence

- **Native tests of the store:** a frame's answers, shortened tapes and where they are valid, every refusal, the full store (filled to the limit read from the constant), lists and notes.
- **The frame interface's properties:** a long-lived instance answers six frames (changing the parameter only, then the boxes only) with the bytes of a fresh instance, with and without shortening; two instances answer an interleaved sequence alike.
- **Identical bytes:** a scripted session of 37 calls gives, call by call, the same status and the same output digest natively and through the real exports of the plain and the SIMD WebAssembly module.
- **Planted faults:** 24, each caught. The first run caught 22; the two left showed gaps (a cell outside only on its upper side; bytes left over after a batch), closed.
- **The product module:** no imports, 13 exports, about 260 kB (it was 344 bytes while it only reported a version).

## Not done

- Speed and the cost per box: G7.
- The corpus: G7.

## Gains over TypeScript

Nothing is visible before K6. What the boundary gives the app then: a formula loaded once per edit instead of per frame; a slider's frame as one call with new numbers; per-cell shortened formulas; refusals that say what is wrong and where.
