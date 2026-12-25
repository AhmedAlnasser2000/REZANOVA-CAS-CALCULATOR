// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { test, expect, type Page } from '@playwright/test';
import { installClipboardCapture, setMathFieldLatex, getMathFieldLatex, openTab } from './helpers';

// EQUATION-ADOPTION1: the New Equation workspace on the real app (worker, presentation, drafts), with screenshots.
const open = async (page: Page) => {
  // Equation is the starting workspace (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B).
  await page.goto('/');
  const workspace = page.getByTestId('new-equation-page');
  await expect(workspace).toBeVisible();
  return workspace;
};
const row = (page: Page, i: number, latex: string) => setMathFieldLatex(page, latex, `new-equation-row-${i}`);
const answer = (page: Page) => page.getByTestId('new-equation-answer');
// A run is over once its answer is current and Stop is off again (the answer shows before it is checked).
async function solve(page: Page) {
  const workspace = page.getByTestId('new-equation-page');
  await workspace.getByRole('button', { name: 'Solve', exact: true }).click();
  await expect(answer(page)).toHaveAttribute('data-outdated', 'false', { timeout: 60000 });
  await expect(workspace.getByRole('button', { name: 'Stop', exact: true })).toBeDisabled({ timeout: 60000 });
}

test('New Equation: answers, systems, assumptions, families, roots and styles', async ({ page }, testInfo) => {
  await installClipboardCapture(page);
  const workspace = await open(page);
  await expect(workspace.getByText(/^Enter to solve · Shift\+Enter for a new row/)).toBeVisible();
  await page.screenshot({ path: testInfo.outputPath('empty.png'), fullPage: true });

  await row(page, 1, 'x^2-5x+6=0');
  await solve(page);
  await expect(answer(page)).toContainText('Answer');
  await workspace.getByText('Verified exactly').click();
  await expect(workspace.getByText(/put back into the original rows exactly/)).toBeVisible();
  await page.screenshot({ path: testInfo.outputPath('quadratic.png'), fullPage: true });
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toBe('x = 2\nx = 3');

  // A system with an excluded point; the earlier answer stays, greyed, until solved again.
  await row(page, 1, 'x^2+y^2=5');
  await row(page, 2, 'xy=2');
  await workspace.getByRole('button', { name: '+ Add row' }).click();
  await row(page, 3, 'x\\ne-1');
  await expect(answer(page)).toHaveAttribute('data-outdated', 'true');
  await expect(workspace.getByText('Answer is for the previous problem —')).toBeVisible();
  await page.screenshot({ path: testInfo.outputPath('outdated.png'), fullPage: true });
  await expect(workspace.getByRole('group', { name: 'Solve for' })).toContainText('y');
  await solve(page);
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toBe('(x, y) = (-2, -1)\n(x, y) = (1, 2)\n(x, y) = (2, 1)');
  await page.screenshot({ path: testInfo.outputPath('system.png'), fullPage: true });

  // Assumptions: with a > 0 only x = ±√a; without it, every case.
  await workspace.getByRole('button', { name: 'Remove row 3' }).click();
  await row(page, 1, 'x^2=a');
  await row(page, 2, 'a>0');
  await expect(workspace.getByText('Assumption: cases where it fails are left out of the answer.')).toBeVisible();
  await solve(page);
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toBe('Assuming a > 0\nx = √a\nx = -√a');
  await page.screenshot({ path: testInfo.outputPath('assumption.png'), fullPage: true });
  await row(page, 2, '');
  await solve(page);
  await expect(answer(page)).toContainText('If');
  await page.screenshot({ path: testInfo.outputPath('cases.png'), fullPage: true });

  // Families, and a root without a closed form in each style.
  await row(page, 1, '\\sin x=\\frac{1}{2}');
  await solve(page);
  await page.screenshot({ path: testInfo.outputPath('family.png'), fullPage: true });
  await row(page, 1, 'x^5-x-1=0');
  await solve(page);
  for (const style of ['Exact', 'Decimal', 'Both']) {
    await workspace.getByRole('button', { name: style, exact: true }).click();
    await page.screenshot({ path: testInfo.outputPath(`root-${style.toLowerCase()}.png`), fullPage: true });
  }
  await workspace.getByRole('button', { name: 'Decimal', exact: true }).click();
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toBe('x ≈ 1.167304\n  the real root of x^5 - x - 1 = 0');

  // Certified numerics: a root without a closed form, and every root in a range.
  await row(page, 1, '\\cos x=x');
  await solve(page);
  await workspace.getByRole('button', { name: 'Decimal', exact: true }).click();
  await workspace.getByText('Certified').click();
  await expect(workspace.getByText(/proven to be the only one in its interval/)).toBeVisible();
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toBe('x ≈ 0.739085\n  the root of x - cos(x) = 0 between 1/2 and 3/4');
  await page.screenshot({ path: testInfo.outputPath('certified.png'), fullPage: true });
  await row(page, 1, 'e^x+\\sin x=0');
  await row(page, 2, '-10\\le x\\le0');
  await solve(page);
  await expect(answer(page)).toContainText(/9\.424697/);
  await page.screenshot({ path: testInfo.outputPath('certified-range.png'), fullPage: true });
  // Certified square systems (PR B): no exact route, one point proven alone in its box.
  await row(page, 1, '\\sin(x+y)=x');
  await row(page, 2, '\\cos(x-y)=y');
  await solve(page);
  await expect(answer(page)).toContainText(/0\.935082/);
  await workspace.getByText('Certified').click();
  await expect(workspace.getByText(/proven to be the only one in its box/)).toBeVisible();
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText))
    .toBe('(x, y) ≈ (0.935082, 0.998020)\n  the solution of y = cos(x - y), sin(x + y) = x with 5/6 ≤ x ≤ 1, 7/8 ≤ y ≤ 10/9');
  await page.screenshot({ path: testInfo.outputPath('certified-system.png'), fullPage: true });
  await row(page, 2, '');

  // Regions (EQUATION-SEMIALGEBRAIC1): cylindrical decomposition, cells written like Mathematica's Reduce.
  await row(page, 1, 'x^2+y^2<1');
  await row(page, 2, 'y>x');
  // Rows without an equation make every name an unknown: x and y.
  await expect(workspace.getByRole('group', { name: 'Solve for' })).toContainText('y');
  await solve(page);
  await workspace.getByRole('button', { name: 'Exact', exact: true }).click();
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText))
    .toBe('-1 < x ≤ -√2/2 and -√(1 - x^2) < y < √(1 - x^2)\nor -√2/2 < x < √2/2 and x < y < √(1 - x^2)');
  await page.screenshot({ path: testInfo.outputPath('region.png'), fullPage: true });
  await row(page, 2, '');
  // ∨ in a row: its tooltip on hover, and the Logic keyboard page.
  await row(page, 1, 'x^2+y^2<1\\lor x>2');
  // The ∨ atom's box, once the field has drawn the row (polled: the row is read and the page settles first).
  const lorBox = () => page.getByTestId('new-equation-row-1').evaluate(el => {
    const f = el as unknown as { getElementInfo(o: number): { latex?: string; bounds?: DOMRect } | undefined; lastOffset: number };
    for (let o = 0; o <= f.lastOffset; o++) {
      const info = f.getElementInfo(o);
      if (info?.latex?.trim() === '\\lor' && info.bounds) return { x: info.bounds.left + info.bounds.width / 2, y: info.bounds.top + info.bounds.height / 2 };
    }
    return undefined;
  });
  await expect.poll(lorBox).toBeDefined();
  const bounds = await lorBox();
  await page.mouse.move((bounds as { x: number }).x, (bounds as { y: number }).y);
  await expect(workspace.getByTestId('new-equation-symbol-tip')).toContainText('or (∨)');
  await page.screenshot({ path: testInfo.outputPath('symbol-tooltip.png'), fullPage: true });
  await solve(page);
  await expect(answer(page)).toBeVisible();
  await page.screenshot({ path: testInfo.outputPath('region-or.png'), fullPage: true });
  // Quantifiers (PR B): ∀ eliminated into a range of the free name; a row with every name quantified is True or False.
  await row(page, 1, '\\forall x: x^2+ax+1>0');
  await solve(page);
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toBe('a ∈ (-2, 2)');
  await page.screenshot({ path: testInfo.outputPath('forall.png'), fullPage: true });
  await row(page, 1, '\\forall x:\\exists y: y>x^2');
  await solve(page);
  await expect(answer(page)).toContainText('True');
  await page.screenshot({ path: testInfo.outputPath('statement.png'), fullPage: true });
  // Several parameters: cases written like Reduce.
  await row(page, 1, 'x^2<a');
  await row(page, 2, 'x>b');
  await workspace.getByRole('button', { name: 'Stop solving for b' }).click().catch(() => undefined);
  await workspace.getByRole('button', { name: 'Stop solving for a' }).click().catch(() => undefined);
  await solve(page);
  await expect(answer(page)).toContainText('No solution');
  await page.screenshot({ path: testInfo.outputPath('parameter-cases.png'), fullPage: true });
  await workspace.getByRole('button', { name: 'Automatic' }).click();
  await row(page, 2, '');

  // Domain conditions the engine applies.
  await row(page, 1, '\\ln(x-1)+\\sqrt{x}=\\sqrt{2}');
  await solve(page);
  await workspace.getByText('Conditions used').click();
  await page.screenshot({ path: testInfo.outputPath('conditions.png'), fullPage: true });
});

test('New Equation: plain non-answers, ℂ refusals, keys, Stop, tabs, drafts and narrow screens', async ({ page }, testInfo) => {
  const workspace = await open(page);
  await row(page, 1, 'e^x+\\sin x=0');
  await solve(page);
  await expect(answer(page)).toContainText('Not solved yet:');
  await expect(workspace.getByTestId('new-equation-verified')).toHaveCount(0);
  await page.screenshot({ path: testInfo.outputPath('unsolved.png'), fullPage: true });

  // Inequalities over ℂ are refused before solving, with Switch to Real.
  await row(page, 1, 'x^2-4\\le0');
  await workspace.getByRole('button', { name: 'Complex', exact: true }).click();
  await expect(workspace.getByRole('button', { name: 'Solve', exact: true })).toBeDisabled();
  await page.screenshot({ path: testInfo.outputPath('complex-inequality.png'), fullPage: true });
  await workspace.getByRole('button', { name: 'Switch to Real' }).click();
  await solve(page);
  await page.screenshot({ path: testInfo.outputPath('inequality.png'), fullPage: true });

  // Shift+Enter adds a row below and focuses it; Enter solves.
  await page.getByTestId('new-equation-row-1').focus();
  await page.keyboard.press('Shift+Enter');
  await expect(workspace.locator('.ne-row')).toHaveCount(3);
  await expect(page.getByTestId('new-equation-row-2')).toBeFocused();
  await row(page, 1, 'x^3=8');
  await page.getByTestId('new-equation-row-1').focus();
  await page.keyboard.press('Enter');
  await expect(answer(page)).toHaveAttribute('data-outdated', 'false', { timeout: 60000 });

  // Stop ends a long run at once.
  await row(page, 1, 'x^{40}-x-1=0');
  await workspace.getByRole('button', { name: 'Complex', exact: true }).click();
  await workspace.getByRole('button', { name: 'Solve', exact: true }).click();
  await expect(workspace.getByRole('button', { name: 'Stop', exact: true })).toBeEnabled();
  await page.screenshot({ path: testInfo.outputPath('running.png'), fullPage: true });
  await workspace.getByRole('button', { name: 'Stop', exact: true }).click();
  await expect(workspace.getByRole('button', { name: 'Stop', exact: true })).toBeDisabled();
  await expect(workspace.getByText('Stopped.')).toBeVisible();

  // Tabs are independent; drafts come back after a reload, answers do not.
  await workspace.getByRole('button', { name: 'New tab', exact: true }).click();
  const tabs = page.locator('[data-testid="workspace-tab"][data-workspace-kind="new-equation"]');
  await expect(tabs).toHaveCount(2);
  expect(await getMathFieldLatex(page, 'new-equation-row-1')).toBe('');
  await row(page, 1, 'x+1=2');
  await page.reload();
  await expect(page.getByTestId('new-equation-page')).toBeVisible();
  await expect(tabs).toHaveCount(2);
  await expect(answer(page)).toHaveCount(0);
  expect(await getMathFieldLatex(page, 'new-equation-row-1')).toContain('x');

  // Narrow screens: nothing shown inside the workspace overflows it (a closed list has no place yet; the tab strip is not this page's).
  await page.setViewportSize({ width: 390, height: 860 });
  await row(page, 1, 'x^2+y^2=5');
  await row(page, 2, 'xy=2');
  await solve(page);
  await page.screenshot({ path: testInfo.outputPath('narrow.png'), fullPage: true });
  const overflow = await workspace.evaluate(el => {
    const box = el.getBoundingClientRect();
    return [...el.querySelectorAll('*')].filter(c => c.checkVisibility({ contentVisibilityAuto: true }) && c.getBoundingClientRect().right > box.right + 1 && !c.closest('.ne-rows-out, .ne-math')).length + Math.max(0, el.scrollWidth - el.clientWidth);
  });
  expect(overflow).toBe(0);
});

// W0B-1 WIRING1 part 1a: the rows are read by the input binder; declaration rows reach the solver.
test('New Equation: declaration rows, constants, slots, units, typed brackets and log₁₀', async ({ page }, testInfo) => {
  await installClipboardCapture(page);
  const workspace = await open(page);
  const solveButton = workspace.getByRole('button', { name: 'Solve', exact: true });

  // A keyword and a space at the start of an empty row make it a declaration row.
  await page.getByTestId('new-equation-row-1').click();
  await page.keyboard.type('param');
  await page.keyboard.press('Space');
  await expect(workspace.getByRole('combobox', { name: 'Row 1 kind' })).toHaveValue('param');

  // The diode equation with its two constants: the constants stay as names in the answer, assumed positive.
  await workspace.getByText('Example ▾').click();
  await workspace.getByRole('menuitem', { name: 'Diode (constants)' }).click();
  await expect(workspace.getByRole('combobox', { name: 'Row 1 meaning' })).toHaveValue('the elementary charge');
  await solve(page);
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toContain('V = kTln(');
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toContain('Assuming q > 0 and k > 0');
  // TIDY1: the condition is read for I, and its complement is "Otherwise".
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toContain('If I > -I_s:');
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toContain('Otherwise:\n  No solution');
  await expect(workspace.getByText('Otherwise', { exact: false }).first()).toBeVisible();
  await page.screenshot({ path: testInfo.outputPath('diode-constants.png'), fullPage: true });

  // A unit stops Solve until the units wave; nothing is solved with it dropped.
  await workspace.getByRole('button', { name: '+ unit' }).first().click();
  await page.keyboard.type('K');
  // Under its row (and in the Problems panel, W0B-1 1b).
  await expect(workspace.getByRole('region', { name: 'Rows' }).getByText(/Units are read from the units wave/)).toBeVisible();
  await expect(solveButton).toBeDisabled();
  await page.screenshot({ path: testInfo.outputPath('unit-blocked.png'), fullPage: true });

  // Square brackets typed in the editor read (MathLive writes them as \lbrack and \rbrack).
  await workspace.getByText('Example ▾').click();
  await workspace.getByRole('menuitem', { name: 'Quadratic' }).click();
  await row(page, 1, '');
  await page.getByTestId('new-equation-row-1').click();
  await page.keyboard.type('x+[1+2]=4');
  expect(await getMathFieldLatex(page, 'new-equation-row-1')).toContain('\\lbrack');
  await solve(page);
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toBe('x = 1');

  // Equation's keypad has log₁₀ in place of a plain log (which is the natural logarithm).
  const layouts = await page.evaluate(() => JSON.stringify((window as unknown as { mathVirtualKeyboard: { layouts: unknown } }).mathVirtualKeyboard.layouts));
  expect(layouts).toContain('log₁₀');
  expect(layouts).not.toContain('"\\\\log\\\\left(#@\\\\right)"');
});

// MathLive moves the focus into a field only after a timer; until the app took the focus at once (W0B-1 WIRING1), keys
// typed in that moment were dropped, or typed into the row before (Shift+Enter, then the first key ended the row above).
test('New Equation: keys typed at once land in the field they were meant for', async ({ page }) => {
  const workspace = await open(page);
  const latex = (id: string) => getMathFieldLatex(page, id);

  // A click, then typing with no pause.
  await page.getByTestId('new-equation-row-1').click();
  await page.keyboard.type('x+y=4');
  expect(await latex('new-equation-row-1')).toBe('x+y=4');

  // Shift+Enter, then typing with no pause: the new row gets every key, the row above none.
  await page.keyboard.press('Shift+Enter');
  await page.keyboard.type('x-y=2');
  await expect(workspace.locator('.ne-row')).toHaveCount(3);
  expect(await latex('new-equation-row-1')).toBe('x+y=4');
  expect(await latex('new-equation-row-2')).toBe('x-y=2');

  // A declaration typed straight through: the keyword, the names, then `where ` opening its own field.
  await page.keyboard.press('Shift+Enter');
  await page.keyboard.type('param a,b where a<b', { delay: 30 });
  await expect(workspace.getByRole('combobox', { name: 'Row 3 kind' })).toHaveValue('param');
  expect(await latex('new-equation-row-3')).toBe('a,b');
  expect(await latex('new-equation-where-3')).toBe('a<b');

  // A click inside text puts the caret there, and the key typed at once goes in at that place.
  const plus = await page.getByTestId('new-equation-row-1').evaluate(el => {
    const leaf = [...(el.shadowRoot?.querySelectorAll('span') ?? [])].find(s => s.textContent === '+' && s.children.length === 0);
    const r = leaf?.getBoundingClientRect();
    return r ? { x: r.x + 1, y: r.y + r.height / 2 } : null;
  });
  expect(plus).not.toBeNull();
  await page.mouse.click(plus!.x, plus!.y);
  await page.keyboard.type('a');
  expect(await latex('new-equation-row-1')).toBe('xa+y=4');
});

test('New Equation: drafts saved before the binder load as math rows', async ({ page }) => {
  await installClipboardCapture(page);
  await page.addInitScript(() => {
    if (localStorage.getItem('rezanova.new-equation.drafts.v2')) return;
    localStorage.setItem('rezanova.new-equation.drafts.v1', JSON.stringify([{ title: 'Old draft', draft: { rows: ['x^2=9'], targets: null, domain: 'real', style: 'exact', limits: { work: 20000000000, allocation: 1000000000000 } } }]));
  });
  const workspace = await open(page);
  expect(await getMathFieldLatex(page, 'new-equation-row-1')).toBe('x^2=9');
  await expect(workspace.getByRole('combobox', { name: 'Row 1 kind' })).toHaveValue('math');
  await solve(page);
  await workspace.getByRole('button', { name: 'Copy text', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toContain('x = 3');
});

// PAGE-FIX (the user's live testing): rows never jump while the binder reads; an empty Solve-for list asks for an
// unknown; the constant-name field has no keyboard or menu icons.
test('New Equation: rows keep their place while the rows are read, and Solve for can be empty', async ({ page }, testInfo) => {
  const workspace = await open(page);
  // Row 2 carries an error note: it must stay put while the rows below are added and changed.
  await row(page, 1, 'x^2=4');
  await workspace.getByRole('button', { name: '+ Add row' }).click();
  await row(page, 2, 'x+');
  await expect(workspace.locator('.ne-row-note')).toHaveCount(1);
  await page.waitForTimeout(600);

  // Each existing row's top, frame by frame for 1.2 s after an action: it may move once (a real change), never back.
  const moves = async (action: () => Promise<void>): Promise<number[]> => {
    // The recorder starts in the page before the action is sent, and reports how often each existing row moved.
    const recording = page.evaluate(() => new Promise<number[]>(resolve => {
      const tops = () => [...document.querySelectorAll('.ne-rows > li')].map(li => Math.round(li.getBoundingClientRect().top));
      const first = tops(), seen = first.map(t => [t]), t0 = performance.now();
      const frame = () => {
        tops().slice(0, first.length).forEach((t, i) => { if (seen[i][seen[i].length - 1] !== t) seen[i].push(t); });
        if (performance.now() - t0 < 1200) requestAnimationFrame(frame); else resolve(seen.map(v => v.length - 1));
      };
      requestAnimationFrame(frame);
    }));
    await action();
    return recording;
  };

  for (const [name, action] of [
    ['+ Add row', async () => { await workspace.getByRole('button', { name: '+ Add row' }).click(); }],
    ['+ Declaration', async () => { await workspace.getByText('+ Declaration ▾').click(); await workspace.getByRole('menuitem', { name: 'param' }).click(); }],
    ['a kind change', async () => { await workspace.getByRole('combobox', { name: 'Row 3 kind' }).selectOption('var'); }],
  ] as const) {
    const changes = await moves(action);
    expect(changes.every(n => n <= 1), `${name}: row moves ${JSON.stringify(changes)}`).toBe(true);
  }
  // No "Reading…" line, and no note under the empty declaration rows; the line beside Solve names one.
  await expect(workspace.getByText('Reading…')).toHaveCount(0);
  await expect(workspace.getByText('The row is empty.')).toHaveCount(0);
  await expect(workspace.getByTestId('new-equation-empty-row')).toHaveText(/^Row \d is empty\.$/);
  await page.screenshot({ path: testInfo.outputPath('rows-steady.png'), fullPage: true });

  // Removing the last chip leaves Solve for empty: a request for an unknown, no row errors, Solve off.
  await workspace.getByText('Example ▾').click();
  await workspace.getByRole('menuitem', { name: 'Quadratic' }).click();
  await workspace.getByRole('button', { name: 'Stop solving for x' }).click();
  await expect(workspace.getByTestId('new-equation-choose-unknown')).toHaveText('Choose an unknown to solve for.');
  await expect(workspace.getByText(/not appear in the other rows/)).toHaveCount(0);
  await expect(workspace.getByRole('button', { name: 'Solve', exact: true })).toBeDisabled();

  // The constant-name field has no keyboard or menu icons.
  await workspace.getByText('Example ▾').click();
  await workspace.getByRole('menuitem', { name: 'Diode (constants)' }).click();
  await expect(workspace.getByRole('combobox', { name: 'Row 1 meaning' })).toHaveValue('the elementary charge');
  const toggles = await page.getByTestId('new-equation-row-1').evaluate(field => ['virtual-keyboard-toggle', 'menu-toggle']
    .map(part => field.shadowRoot?.querySelector(`[part="${part}"]`))
    .map(el => (el ? getComputedStyle(el).display : 'none')));
  expect(toggles).toEqual(['none', 'none']);
});

// W0B-1 WIRING1 part 1b (user decisions 2026-12-06): the Names and Problems panels beside the rows from 1000 px and
// after the answer below that; warnings only in the panel, so rows never move as they come and go; hiding a rule
// with Undo, and its switch in Settings → Equation; Ctrl+Shift+M and Tab reach the panel.
test('New Equation: the Names and Problems panels, hiding a rule, and the layout', async ({ page }, testInfo) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const workspace = await open(page);
  const side = workspace.getByRole('complementary', { name: 'Names and problems' });
  const problems = workspace.getByTestId('new-equation-problems');
  const rows = workspace.getByRole('region', { name: 'Rows' });
  await row(page, 1, 'x^2=4');
  await workspace.getByText('+ Declaration ▾').click();
  await workspace.getByRole('menuitem', { name: 'param' }).click();
  // A blank draft has two rows, so the declaration is row 3.
  await row(page, 3, 'k');
  await expect(problems).toContainText('declared but not used');
  await expect(rows).not.toContainText('declared but not used');

  // Beside the rows: to their right, starting level with them.
  const [rowsBox, sideBox] = [await rows.boundingBox(), await side.boundingBox()];
  expect(sideBox!.x).toBeGreaterThanOrEqual(rowsBox!.x + rowsBox!.width);
  expect(sideBox!.y).toBeLessThan(rowsBox!.y + rowsBox!.height);
  await page.screenshot({ path: testInfo.outputPath('panel-wide.png'), fullPage: true });

  // Using k clears the warning, and declaring a second unused name brings one back: no row moves either time.
  const moves = async (action: () => Promise<void>): Promise<number[]> => {
    const recording = page.evaluate(() => new Promise<number[]>(resolve => {
      const tops = () => [...document.querySelectorAll('.ne-rows > li')].map(li => Math.round(li.getBoundingClientRect().top));
      const first = tops(), seen = first.map(t => [t]), t0 = performance.now();
      const frame = () => {
        tops().slice(0, first.length).forEach((t, i) => { if (seen[i][seen[i].length - 1] !== t) seen[i].push(t); });
        if (performance.now() - t0 < 1200) requestAnimationFrame(frame); else resolve(seen.map(v => v.length - 1));
      };
      requestAnimationFrame(frame);
    }));
    await action();
    return recording;
  };
  const used = await moves(() => row(page, 1, 'x^2=k'));
  await expect(problems).not.toContainText('declared but not used');
  expect(used, `rows moved ${JSON.stringify(used)}`).toEqual([0, 0, 0]);
  const unused = await moves(() => row(page, 3, 'k,m'));
  await expect(problems).toContainText('declared but not used');
  expect(unused, `rows moved ${JSON.stringify(unused)}`).toEqual([0, 0, 0]);

  // Hide the rule, Undo, hide it again: Settings → Equation shows its switch off.
  await problems.getByRole('button', { name: 'Hide this rule' }).click();
  await expect(problems).not.toContainText('declared but not used');
  await expect(problems.getByRole('status')).toContainText('“A declaration used nowhere” is hidden.');
  await problems.getByRole('button', { name: 'Undo' }).click();
  await expect(problems).toContainText('declared but not used');
  await problems.getByRole('button', { name: 'Hide this rule' }).click();
  await expect(problems.getByRole('button', { name: '1 hidden' })).toBeVisible();

  // Keyboard: Ctrl+Shift+M from a row reaches the panel's heading; Tab goes on into the panel.
  await page.getByTestId('new-equation-row-1').focus();
  await page.keyboard.press('Control+Shift+M');
  await expect(problems.getByRole('heading', { name: 'Problems' })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(problems.getByRole('button', { name: '1 hidden' })).toBeFocused();

  await openTab(page, 'Settings');
  await page.getByTestId('settings-category-equation').click();
  const unusedSwitch = page.getByTestId('equation-rule-unused');
  await expect(unusedSwitch).not.toBeChecked();
  // The switch's box takes no pointer; its label does.
  await unusedSwitch.locator('xpath=..').click();
  await expect(unusedSwitch).toBeChecked();
  await page.getByRole('tab', { name: /^Equation/ }).click();
  await expect(problems).toContainText('declared but not used');

  // Below 1000 px the panel follows the answer.
  await solve(page);
  await page.setViewportSize({ width: 800, height: 900 });
  const [answerBox, narrowSide] = [await answer(page).boundingBox(), await side.boundingBox()];
  expect(narrowSide!.y).toBeGreaterThanOrEqual(answerBox!.y + answerBox!.height);
  await page.screenshot({ path: testInfo.outputPath('panel-narrow.png'), fullPage: true });
});

// W0B-1 1c (user decisions 2026-12-06): typed spaces raise no hint; every page fills the window; the focus ring is
// blue and a tab's ring is not cut; the Instrument look (LCD fields, a declaration's key beside its field at phone
// width); high contrast reaches the Equation page.
test('New Equation: the look, spaces, full-window pages, focus and high contrast', async ({ page }, testInfo) => {
  const workspace = await open(page);
  const problems = page.getByTestId('new-equation-problems');

  // Space types \quad in the page's editor; the binder no longer reports spacing.
  await page.getByTestId('new-equation-row-1').click();
  await page.keyboard.type('x');
  await page.keyboard.press('Space');
  await page.keyboard.type('+');
  await page.keyboard.press('Space');
  await page.keyboard.type('1=3');
  await expect.poll(() => getMathFieldLatex(page, 'new-equation-row-1')).toContain('\\quad');
  await expect(page.getByTestId('new-equation-problem-counts')).toHaveText('no errors, no warnings, no hints');
  await expect(problems).not.toContainText('quad');

  // The rows are LCD fields: the theme's sage gradient on the field itself.
  const fieldPaint = await page.getByTestId('new-equation-row-1').evaluate(el => getComputedStyle(el).backgroundImage);
  expect(fieldPaint).toContain('linear-gradient');
  // The MathLive package's colour variables reach the field (its mle-field class): the caret takes the LCD's ink.
  const caret = await page.getByTestId('new-equation-row-1').evaluate(el => getComputedStyle(el).getPropertyValue('--caret-color').trim());
  expect(caret).toBe('#15251b');

  // Keyboard focus on a tab: the ring is #6ea8ff and drawn inside the tab, so nothing clips it.
  await page.locator('.workspace-tab-main').first().focus();
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Tab');
  const ring = await page.evaluate(() => { const s = getComputedStyle(document.activeElement as Element); return { color: s.outlineColor, offset: s.outlineOffset }; });
  expect(ring).toEqual({ color: 'rgb(110, 168, 255)', offset: '-3px' });

  // Settings, Guide and History fill the window alike.
  for (const viewport of [{ width: 1280, height: 860 }, { width: 1920, height: 1080 }]) {
    await page.setViewportSize(viewport);
    const boxes: Record<string, { width: number; height: number }> = {};
    for (const [item, id] of [['Settings', 'settings-page'], ['Guide', 'guide-page'], ['History', 'history-page']] as const) {
      await openTab(page, item);
      await expect(page.getByTestId(id)).toBeVisible();
      const box = await page.locator('.app-page').first().boundingBox();
      boxes[id] = { width: Math.round(box!.width), height: Math.round(box!.height) };
    }
    expect(boxes['settings-page']).toEqual(boxes['history-page']);
    expect(boxes['guide-page']).toEqual(boxes['history-page']);
    expect(boxes['settings-page'].width).toBe(viewport.width);
  }
  await page.screenshot({ path: testInfo.outputPath('full-window.png') });

  // High contrast (Settings → Display) lifts the Equation page's ink too.
  await page.setViewportSize({ width: 1280, height: 900 });
  const ink = () => workspace.evaluate(el => getComputedStyle(el).color);
  await page.getByRole('tab', { name: /^Equation/ }).click();
  const plainInk = await ink();
  await page.getByRole('tab', { name: /^Settings/ }).first().click();
  await page.getByTestId('settings-category-display').click();
  await page.getByRole('switch', { name: /high contrast/i }).locator('xpath=..').click();
  await page.getByRole('tab', { name: /^Equation/ }).click();
  await expect.poll(ink).toBe('rgb(255, 255, 255)');
  expect(plainInk).not.toBe('rgb(255, 255, 255)');

  // Phone width: a declaration's key sits above its field, which has the row's width (OFFLINE1 decision 20, A).
  await page.setViewportSize({ width: 390, height: 844 });
  await page.getByRole('combobox', { name: 'Row 1 kind' }).selectOption('param');
  const key = await page.getByRole('combobox', { name: 'Row 1 kind' }).boundingBox();
  const field = await page.getByTestId('new-equation-row-1').boundingBox();
  expect(key!.y + key!.height).toBeLessThanOrEqual(field!.y);
  expect(field!.width).toBeGreaterThan(390 * 0.75);
  await expect(page.getByRole('combobox', { name: 'Row 1 kind' })).toHaveValue('param');
  await page.screenshot({ path: testInfo.outputPath('phone.png'), fullPage: true });
});

test('Equation pickers fit a wide short window without scrolling the page', async ({ page }, info) => {
  await page.setViewportSize({width:2320, height:809});
  const workspace = await open(page);
  await workspace.getByText('Example ▾').click();
  await workspace.getByRole('menuitem', {name:'Region'}).click();
  await expect(workspace.locator('.ne-row')).toHaveCount(2);
  const size = await workspace.boundingBox();
  expect(size!.width).toBeGreaterThan(2100);
  // The frame around the page reaches the window's bottom (APP-FRAME1).
  const frame = await page.locator('.active-surface--page').boundingBox();
  expect(Math.round(frame!.y + frame!.height)).toBeGreaterThanOrEqual(809);
  const position = () => workspace.evaluate(el => [window.scrollY, document.documentElement.scrollHeight, el.scrollTop, el.scrollHeight]);
  for (const label of ['Example ▾', '+ Declaration ▾']) {
    const before = await position();
    await workspace.getByText(label).click();
    const menu = workspace.getByRole('menu');
    await expect(menu).toBeVisible();
    await expect(menu.getByRole('menuitem').last()).toBeInViewport({ratio:1});
    expect(await position()).toEqual(before);
    await page.screenshot({path:info.outputPath(label.startsWith('+')?'declaration.png':'examples.png')});
    await page.keyboard.press('Escape');
    await expect(menu).toBeHidden();
  }
});

test('Equation keeps the extended diode answer and assumptions after verifier memory exhaustion', async ({page}, info) => {
  // Solve in the real worker. Inject the memory outcome at its preview boundary
  // so CI does not need to exhaust the WebAssembly heap to reproduce the report.
  await page.addInitScript(() => {
    const NativeWorker = window.Worker;
    window.Worker = class extends NativeWorker {
      constructor(url:string | URL, options?:WorkerOptions) {
        super(url, options);
        if (String(url).includes('engine.worker')) this.addEventListener('message', event => {
          if (event.data.type !== 'preview') return;
          this.terminate();
          setTimeout(() => this.dispatchEvent(new MessageEvent('message', {data:{type:'done', outcome:{kind:'memory'}}})));
        });
      }
    };
  });
  await installClipboardCapture(page);
  const workspace = await open(page);
  await workspace.getByText('Example ▾').click();
  await workspace.getByRole('menuitem', {name:'Diode (constants)'}).click();
  await row(page, 5, 'I=I_{s}\\left(e^{\\frac{qV}{kT}}-1\\right)+hg');
  await workspace.getByText('+ Declaration ▾').click();
  await workspace.getByRole('menuitem', {name:'let',exact:true}).click();
  await row(page, 6, 'h=cv+b^2');
  await solve(page);
  await expect(answer(page)).toHaveAttribute('data-checked','no');
  await expect(answer(page)).toContainText('ran out of memory');
  await expect(answer(page)).not.toContainText('No answer');
  await workspace.getByRole('button',{name:'Copy text',exact:true}).click();
  await expect.poll(() => page.evaluate(() => window.__calcwizClipboardText)).toContain('V = kTln(');
  expect(await page.evaluate(() => window.__calcwizClipboardText)).toContain('Assuming q > 0 and k > 0');
  await page.screenshot({path:info.outputPath('diode-memory.png'),fullPage:true});
});
