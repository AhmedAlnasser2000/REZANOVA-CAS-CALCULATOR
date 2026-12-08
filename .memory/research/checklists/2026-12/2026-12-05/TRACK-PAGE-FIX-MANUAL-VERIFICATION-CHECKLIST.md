# PAGE-FIX Manual Verification Checklist

Date: 2026-12-05. For the user's next round of live testing on the Equation page.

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

- An empty Solve-for list is allowed and asks for an unknown.
- Deleting a row drops the chosen letters that no longer appear.
- Rows no longer jump while the page reads them.
- Messages are plain.
- The constant picker renders its symbols.
- Errors mark the field they name.
- The constant-name field has no icons.

## Manual App Steps

1. **Rows:** param k > 0, constant k₁ (Boltzmann's constant), kx = 1.
   - Remove the x chip.
   - Expected: "Choose an unknown to solve for." under the bar, no errors on the rows, and Solve off. "Automatic" brings x back.
2. **Deleting a row:** rows x + y = 1 and z = 2, with Solve for x and z. Delete row 2.
   - Expected: z leaves Solve for, x stays, and the list is never reset to Automatic.
3. **A circular let:** let u = v + 1, let v = u − 1, ux = 5, solving for x.
   - Expected: the cycle is reported on rows 1 and 2, and nothing says x is missing.
4. **No jumping:** with a few rows, click "+ Add row", then "+ Declaration ▾ → param", then change a row's kind.
   - Expected: no row moves up and down.
   - Expected: no "Reading…" and no "The row is empty." under a new row; the line beside Solve says which row is empty.
5. **Constants:**
   - type "planck" in a constant's meaning. Expected: the list shows ℏ and h as symbols, not \hbar.
   - declare param k > 0 and constant k (Boltzmann). Expected: the red mark is on the name k, not on the meaning box.
   - Expected: the name field shows no keyboard or menu icons.
6. **Messages:**
   - x + iy = 1 in Real mode, solving for x and y. Expected: "Not supported: in Real mode, an equation with the imaginary unit is solved only for one unknown without parameters", with no gate ID.
   - a function row with f(x+1)=2. Expected: it says to declare f(t) and write the equation in a Math row.
   - a sequence row with a_n. Expected: it asks for a(n).

## Expected Results

As above, with no console errors. Complex mode with R, L, ω > 0 still says "Inequalities need real numbers.", by the user's decision.
