# W0B-1 Part 1c Manual Verification Checklist

Date: 2026-12-06. For the user's live testing of the Equation page's look.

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

## What Is Achieved Now

- **The Instrument look:** pale LCD fields, recessed keys in each kind's colour, Solve as the one bright control, the answer on a larger LCD.
- **No hint for spaces** you type.
- **Settings and Guide fill the window** like History.
- **Blue focus rings,** whole on the tabs.

## Steps

1. **Spaces.** Type `x + 1 = 3` with spaces in a row. The Problems panel says "no errors, no warnings, no hints".
2. **Pasted formatting.** Paste `\displaystyle x=1`. One hint names "display style" in words.
3. **Declarations.** Choose Example → Diode (constants). The constant rows show violet, the param row teal, the var row cyan: on the key, the field's left band and the Names panel's chips.
4. **Solve.** Solve is amber; Real/Complex is a recessed switch with the selected half in blue. The answer sits on a larger sage display.
5. **An error.** Type `x^2+`. The row's field gets a red inner edge, the note is red, and Solve dims.
6. **Settings and Guide.** Open both from the tab menu: each fills the window like History.
7. **Focus.** Press Tab through the tab strip: each tab shows a whole blue ring.
8. **High contrast.** Settings → Display → High contrast, then back to Equation: the text turns white.
9. **Phone width.** Narrow the window below 600 px: each declaration's key stays beside its field; a constant's meaning takes its own line.
10. **The role colours.** Say which colours to change; they are tuned before 1c merges.

## Known limits

- History still shows LaTeX by default (its own gate after Wave 0).
- MathLive's keyboard and menu icons take room in narrow fields on phones (pain log; the native editor's work).
