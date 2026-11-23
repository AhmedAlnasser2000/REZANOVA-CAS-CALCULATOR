# Construction-height handoff — manual checks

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

## What is achieved now

- Gate A foundation checking is recorded separately. Gate B has passed final acceptance and removes the construction-height guard.
- Deep tower computation is a private backend capability. This gate adds no new editor input classes. Testing stops at height 32 without introducing an implementation ceiling.

## Manual app steps and expected results

1. Open Calculus → New Integration. Enter `\int 1/(x^2+1)\,dx` and integrate. The answer retains its formal logarithms, definitions, exclusions and arbitrary integration constant. Checking reaches Verified; saved-file preparation completes afterward.
2. Expand the formula and original condition entries. Copy the formula in each view. The mathematical value and restrictions agree, and the result remains readable at a narrow width.
3. Export the saved problem and open it again. Fresh replay produces the same checked answer. It preserves the producing request independently of later edits to the original tab.
4. Integrate `\int e^x\,dx`, then `\int e^x/x\,dx`. The existing exponential adoption shows a checked primitive for the first and verified non-elementarity for the second. No broader tower-input adoption is implied.
5. Set the work budget very low and compute again. The stop is an execution-limit result, never a non-elementarity claim. Restore the normal budget afterward.
6. Stop checking, stop export, edit/restart and close a busy tab. Unchecked and verified answers retain their respective status; cancelled or stale messages cannot overwrite a newer request. Deterministically held delivery and checking-failure states are also covered by the Integration stage Playwright scenario.

Production Chromium acceptance passed all 11 scenarios. Visual inspection covered the rational and exponential answer cards, compact and expanded formulas, conditions, the saved negative result, and unchecked, verified-before-export, stopped and failed states. The narrow view contains wider formulas within the existing horizontal formula scroller. No page-level overflow was observed.
