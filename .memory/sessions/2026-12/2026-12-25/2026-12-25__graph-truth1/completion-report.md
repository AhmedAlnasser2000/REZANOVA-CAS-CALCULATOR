# Completion report — GRAPH-TRUTH1: what is untrue or broken in the Graphing page

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## Authority

The order of [the look](../../../../../docs/architecture/graphing/graphing-look.md) §6, chosen by the owner on 2026-12-25, and his go-ahead the same day with the 3D controls and changeable key bindings added (T2). Interface work only: the TypeScript engine gets no new kernel code. Root only, no subagents. One commit per step, each after its report and the owner's word; one pull request at the end.

| Step | Content | State |
| --- | --- | --- |
| T1 | Points and labels | built |
| T2 | 3D numbers, light and controls, with changeable keys and mouse buttons (a page to try them first) | next |
| T3 | Axis numbers | planned |
| T4 | Colours and small defects | planned |
| T5 | Messages | planned |
| T6 | Lines | planned |

## T1 (`ui`): points and labels

**What a person sees.**

- A click on or beside a named point takes the point, with its name. The label stays until the next click, Escape or a move of the view.
- A click on the label, or Enter, opens up to sixteen digits and one sentence on how the value is known.
- The PROVED and VERIFIED pills are gone, on the graph, on complex maps and in Analyze.
- A number says how well it is known by how it is written: `2√3`, `0.347296…`, `1.00000`, `≈ 4`.
- A trace at no special point reads at the shortest decimal inside the clicked pixel, and the height is computed there.
- A curve stays selected while the view is moved or zoomed.

**How it is built.**

- `src/app/graphing/ptx/ptx-number-text.ts` writes every value from its state (exact, proved with a bound, not proved). The digits are cut from the exact decimal expansion of both ends of the proved range.
- `src/lib/graphing/analysis/known-value.ts` asks the existing solver port for exact rational values, exact roots, the exact vertex of a quadratic and guaranteed ranges.
- Analysis gives every height its own bound: roots, intercepts, turning points and crossings, on plain, piecewise, parametric, polar and implicit curves.

**Faults found on the way, and fixed.**

- Rounded coordinates were called exact (x² and y = 2 at "1.4142135623731"; now √2).
- The bound of a proved point on a curve was half the range it can lie in; it is now the whole range.
- A line's and a piecewise curve's guaranteed ranges never reached the finder for curves, so their crossings with a circle stayed unproved.
- A pointer step still waiting for its frame could hide the label of the curve clicked next. The new code brought this in, and it was caught before the report.

**Left as it is.** "≈" stays where today's engine proves nothing; the kernel removes it (K5, K6).
