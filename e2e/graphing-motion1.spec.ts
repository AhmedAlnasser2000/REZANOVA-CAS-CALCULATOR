import { expect, test, type Page } from '@playwright/test';

async function openGraph(page: Page) {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto('/');
  await page.getByTestId('workspace-tab-add-menu').click();
  await page.getByRole('menuitem', { name: 'New Graph' }).click();
  await expect(page.getByTestId('graph-page')).toBeVisible();
}

async function enterExpression(page: Page, latex: string) {
  await page.locator('math-field').last().evaluate((element, value) => {
    const mathField = element as HTMLElement & { setValue: (source: string) => void };
    mathField.setValue(value);
    mathField.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
    mathField.blur();
  }, latex);
  await page.waitForTimeout(900);
}

const slider = (page: Page) => page.getByRole('slider', { name: 'a slider' });
const readout = (page: Page) => page.locator('output[aria-label="a value"]');
const field = (page: Page, name: 'value' | 'step') => page.locator(`input[aria-label="a ${name}"]`);

/** Presses the slider at one share of its track and moves, still pressed, to another. */
async function dragTo(page: Page, from: number, to: number) {
  const box = (await slider(page).boundingBox())!;
  const at = (share: number) => box.x + 8 + (box.width - 16) * share;
  const y = box.y + box.height / 2;
  await page.mouse.move(at(from), y);
  await page.mouse.down();
  await page.mouse.move(at(to), y, { steps: 12 });
}

test.describe('GRAPH-MOTION1 the dragged slider', () => {
  test('draws a dragged slider from the live lane and saves it once, at release', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=\\sin(ax)');
    const host = page.getByTestId('graph-viewport');
    const saved = page.getByTestId('graph-scene-paths').locator('path');
    const live = page.getByTestId('graph-scene-gesture-paths').locator('path');
    await expect(saved).toHaveCount(1);
    const before = await saved.getAttribute('d');

    await dragTo(page, 0.7, 0.9);
    // Still pressed: the curve is a live picture, the readout follows, and the document is untouched.
    await expect(host).toHaveAttribute('data-live', 'true');
    await expect(live).toHaveCount(1);
    await expect(saved).toBeHidden();
    await expect(readout(page)).not.toHaveText('1.00');
    await expect(field(page, 'value')).toHaveValue('1');
    expect(await saved.getAttribute('d')).toBe(before);
    const liveCurve = await live.getAttribute('d');
    expect(liveCurve).not.toBe(before);

    await page.mouse.up();
    await expect(host).toHaveAttribute('data-live', 'false');
    const shown = await readout(page).textContent();
    expect(Number(shown)).toBeGreaterThan(1);
    await expect(field(page, 'value')).toHaveValue(String(Number(shown)));
    // The saved picture takes the live one's place.
    await expect(live).toHaveCount(0);
    await expect(saved).toBeVisible();
    await expect.poll(() => saved.getAttribute('d')).not.toBe(before);

    // The whole drag is one step back.
    await page.getByRole('button', { name: 'Undo graph edit' }).click();
    await expect(field(page, 'value')).toHaveValue('1');
    await expect(readout(page)).toHaveText('1.00');
  });

  test('a new slider is continuous with an exact readout, and a typed step makes it snap', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=ax');
    await expect(field(page, 'step')).toHaveValue('');

    await dragTo(page, 0.7, 0.83);
    await page.mouse.up();
    // The track is a few hundred pixels for a range of 6: the grid is hundredths.
    await expect(readout(page)).toHaveText(/^-?\d\.\d\d$/);
    const continuous = await readout(page).textContent();
    await expect(field(page, 'value')).toHaveValue(String(Number(continuous)));
    expect(Number.isInteger(Number(continuous) * 2)).toBe(false);

    await field(page, 'step').fill('0.5');
    await field(page, 'step').blur();
    await dragTo(page, 0.7, 0.83);
    await page.mouse.up();
    const stepped = Number(await readout(page).textContent());
    expect(Number.isInteger(stepped * 2)).toBe(true);
    await expect(field(page, 'value')).toHaveValue(String(stepped));

    // Clearing the step makes the slider continuous again.
    await field(page, 'step').fill('');
    await field(page, 'step').blur();
    await expect(field(page, 'step')).toHaveValue('');
    await dragTo(page, 0.2, 0.33);
    await page.mouse.up();
    expect(Number.isInteger(Number(await readout(page).textContent()) * 2)).toBe(false);
  });

  test('an arrow key moves one grid step and saves when the key is released', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=ax');
    await slider(page).focus();
    await page.keyboard.down('ArrowRight');
    await expect(readout(page)).toHaveText('1.01');
    await expect(field(page, 'value')).toHaveValue('1');
    await page.keyboard.up('ArrowRight');
    await expect(field(page, 'value')).toHaveValue('1.01');
    await page.keyboard.press('ArrowLeft');
    await page.keyboard.press('ArrowLeft');
    await expect(field(page, 'value')).toHaveValue('0.99');
  });

  test('markers wait while the slider moves and return where it rests', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=x^2-a');
    const host = page.getByTestId('graph-viewport');
    const box = (await host.boundingBox())!;
    const [xMin, xMax, yMin, yMax] = (await host.getAttribute('data-viewport'))!.split(',').map(Number) as [number, number, number, number];
    // Selecting the curve at its lowest point (0, -1) shows its points of interest.
    await page.mouse.click(box.x + (0 - xMin) / (xMax - xMin) * box.width, box.y + (yMax + 1) / (yMax - yMin) * box.height);
    const dots = page.getByTestId('graph-ptx-dot');
    await expect(dots).not.toHaveCount(0, { timeout: 8_000 });
    const layer = page.locator('.graph-ptx-dots');
    await expect(layer).toHaveCSS('visibility', 'visible');

    await dragTo(page, 0.667, 0.9);
    await expect(layer).toHaveCSS('visibility', 'hidden');
    await page.mouse.up();
    // At rest the points found for the old value are gone; the new ones arrive for the new value.
    await expect(layer).toHaveCSS('visibility', 'visible');
    await expect(dots).not.toHaveCount(0, { timeout: 8_000 });
    const roots = await dots.evaluateAll((nodes) => nodes.map((node) => (node as HTMLElement).getBoundingClientRect().x));
    const root = Math.sqrt(Number(await readout(page).textContent()));
    const expected = box.x + (root - xMin) / (xMax - xMin) * box.width;
    expect(roots.some((x) => Math.abs(x - expected) < 12)).toBe(true);
  });

  test('a GPU-drawn graph follows the live value without the document changing', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'x^2+y^2=a^2+1');
    const canvas = page.locator('.graph-svg-gpu-slot canvas');
    await expect(canvas).toBeVisible();
    const picture = () => canvas.evaluate((node) => (node as HTMLCanvasElement).toDataURL().length);
    const before = await picture();
    await dragTo(page, 0.667, 0.95);
    await expect(page.getByTestId('graph-viewport')).toHaveAttribute('data-live', 'true');
    await expect(field(page, 'value')).toHaveValue('1');
    await expect.poll(picture).not.toBe(before);
    await page.mouse.up();
    await expect(field(page, 'value')).not.toHaveValue('1');
  });
});
