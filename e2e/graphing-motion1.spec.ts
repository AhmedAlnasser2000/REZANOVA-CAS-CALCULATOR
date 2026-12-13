// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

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
    // The Value field follows the hand as the readout does.
    expect(Number(await field(page, 'value').inputValue())).toBe(Number(await readout(page).textContent()));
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
    // Key still down: the motion is live, not yet saved.
    await expect(page.getByTestId('graph-viewport')).toHaveAttribute('data-live', 'true');
    await page.keyboard.up('ArrowRight');
    await expect(page.getByTestId('graph-viewport')).toHaveAttribute('data-live', 'false');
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
    await expect.poll(picture).not.toBe(before);
    await page.mouse.up();
    await expect(page.getByTestId('graph-viewport')).toHaveAttribute('data-live', 'false');
    await expect(field(page, 'value')).not.toHaveValue('1');
  });
});

const play = (page: Page) => page.getByRole('button', { name: 'Play a' });
const pause = (page: Page) => page.getByRole('button', { name: 'Pause a' });
const options = (page: Page) => page.getByRole('button', { name: 'a play options' });

/** The knob's value on every display frame for `ms`. */
async function watchKnob(page: Page, ms: number) {
  return page.evaluate((duration) => new Promise<number[]>((resolve) => {
    const knob = document.querySelector<HTMLInputElement>('input[aria-label="a slider"]')!;
    const seen: number[] = [];
    const began = performance.now();
    const tick = () => {
      seen.push(Number(knob.value));
      if (performance.now() - began < duration) requestAnimationFrame(tick); else resolve(seen);
    };
    requestAnimationFrame(tick);
  }), ms);
}

async function choose(page: Page, name: string) {
  await options(page).click();
  await page.getByRole('menuitemradio', { name }).click();
  await page.keyboard.press('Escape');
}

test.describe('GRAPH-MOTION1 Play', () => {
  test('glides back and forth on every frame, and pausing saves an exact value in one step', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=\\sin(ax)');
    const host = page.getByTestId('graph-viewport');
    const saved = page.getByTestId('graph-scene-paths').locator('path');
    const before = await saved.getAttribute('d');
    await expect(options(page)).toHaveText('1×');

    await play(page).click();
    await expect(pause(page)).toBeVisible();
    await expect(host).toHaveAttribute('data-live', 'true');
    const seen = await watchKnob(page, 3500);
    // A new value on nearly every frame, and nothing outside the range.
    const changed = seen.filter((value, index) => index > 0 && value !== seen[index - 1]).length;
    expect(changed).toBeGreaterThan(seen.length * 0.9);
    expect(Math.max(...seen)).toBeLessThanOrEqual(3);
    expect(Math.min(...seen)).toBeGreaterThanOrEqual(-3);
    // From 1 it reaches the maximum (after 1.7 s) and comes back down.
    expect(Math.max(...seen)).toBeGreaterThan(2.9);
    expect(seen.at(-1)!).toBeLessThan(Math.max(...seen) - 0.5);
    // Nothing was saved while it played: the saved picture is still the one from before.
    expect(await saved.getAttribute('d')).toBe(before);

    await pause(page).click();
    await expect(play(page)).toBeVisible();
    await expect(host).toHaveAttribute('data-live', 'false');
    const shown = (await readout(page).textContent())!;
    // The slider rests on a grid value, and the readout is exactly it.
    expect(shown).toMatch(/^-?\d+\.\d{2}$/);
    await expect(field(page, 'value')).toHaveValue(String(Number(shown)));
    await expect(slider(page)).toHaveValue(String(Number(shown)));
    // The whole play is one step back.
    await page.getByRole('button', { name: 'Undo graph edit' }).click();
    await expect(readout(page)).toHaveText('1.00');
  });

  test('play once stops by itself at the maximum and saves there', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=\\sin(ax)');
    await choose(page, 'Once');
    await choose(page, 'Speed 4×');
    await expect(options(page)).toHaveText('4×');
    await play(page).click();
    // From 1 to 3 at four times the speed: 0.4 s.
    await expect(play(page)).toBeVisible({ timeout: 3000 });
    await expect(readout(page)).toHaveText('3.00');
    await expect(field(page, 'value')).toHaveValue('3');
    // Pressed again at the maximum, it starts over from the minimum.
    await play(page).click();
    const seen = await watchKnob(page, 300);
    expect(Math.min(...seen)).toBeLessThan(0);
    await expect(play(page)).toBeVisible({ timeout: 3000 });
    await expect(readout(page)).toHaveText('3.00');
  });

  test('repeat jumps back to the minimum, and the chosen mode and speed are kept', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=\\sin(ax)');
    await choose(page, 'Repeat');
    await choose(page, 'Speed 2×');
    await play(page).click();
    const seen = await watchKnob(page, 1600);
    await pause(page).click();
    // One jump down by nearly the whole range; otherwise it only rises.
    const drops = seen.filter((value, index) => index > 0 && value < seen[index - 1]!);
    expect(drops.length).toBe(1);
    expect(Math.max(...seen)).toBeGreaterThan(2.8);
    expect(drops[0]!).toBeLessThan(-2.5);
    await options(page).click();
    await expect(page.getByRole('menuitemradio', { name: 'Repeat' })).toHaveAttribute('aria-checked', 'true');
    await expect(page.getByRole('menuitemradio', { name: 'Speed 2×' })).toHaveAttribute('aria-checked', 'true');
  });

  test('play indefinitely carries the maximum along, and rests in the grown range', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=\\sin(ax)');
    await choose(page, 'Indefinitely');
    await choose(page, 'Speed 4×');
    await play(page).click();
    await page.waitForTimeout(1200);
    await pause(page).click();
    const shown = Number(await readout(page).textContent());
    expect(shown).toBeGreaterThan(4);
    await expect(page.locator('input[aria-label="a max"]')).toHaveValue(String(shown));
    await expect(slider(page)).toHaveValue(String(shown));
    // One step back restores both the value and the range.
    await page.getByRole('button', { name: 'Undo graph edit' }).click();
    await expect(page.locator('input[aria-label="a max"]')).toHaveValue('3');
    await expect(readout(page)).toHaveText('1.00');
  });

  test('a typed step leaves only step values while playing', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=\\sin(ax)');
    await field(page, 'step').fill('1');
    await field(page, 'step').blur();
    await choose(page, 'Speed 2×');
    await play(page).click();
    const seen = await watchKnob(page, 2600);
    await pause(page).click();
    expect(seen.every((value) => Number.isInteger(value))).toBe(true);
    expect(new Set(seen).size).toBeGreaterThanOrEqual(5);
    expect(Number.isInteger(Number(await readout(page).textContent()))).toBe(true);
  });

  test('a grabbed knob follows the hand, and Play carries on from the release', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=\\sin(ax)');
    await choose(page, 'Speed ¼×');
    await play(page).click();
    await dragTo(page, 0.6, 0.2);
    // Held: the knob stays with the hand although Play is on.
    const held = await watchKnob(page, 300);
    expect(new Set(held).size).toBe(1);
    expect(held[0]!).toBeLessThan(-1.5);
    await expect(pause(page)).toBeVisible();
    await page.mouse.up();
    // Released: still playing, from where the hand let go.
    const after = await watchKnob(page, 500);
    await expect(pause(page)).toBeVisible();
    expect(Math.abs(after[0]! - held[0]!)).toBeLessThan(0.05);
    expect(after.at(-1)!).not.toBe(after[0]);
    await pause(page).click();
    await expect(play(page)).toBeVisible();
    // The grab was not saved on its own: one step back returns to the value before Play.
    await page.getByRole('button', { name: 'Undo graph edit' }).click();
    await expect(readout(page)).toHaveText('1.00');
  });

  test('a slider that is playing when its page is left lands and is saved, and is not playing on return', async ({ page }) => {
    await openGraph(page);
    await enterExpression(page, 'a=1');
    await enterExpression(page, 'y=\\sin(ax)');
    await play(page).click();
    await expect(pause(page)).toBeVisible();
    await page.waitForTimeout(700);
    // Another Graph tab takes the page's place.
    await page.getByTestId('workspace-tab-add-menu').click();
    await page.getByRole('menuitem', { name: 'New Graph' }).click();
    await expect(page.getByTestId('graph-parameter-a')).toHaveCount(0);
    // Back on the first tab: not playing, and resting on an exact value other than the one it started from.
    await page.locator('[data-testid="workspace-tab"][data-workspace-kind="graphing"]').first().getByRole('tab').click();
    await expect(play(page)).toBeVisible();
    const shown = (await readout(page).textContent())!;
    expect(shown).toMatch(/^-?\d+\.\d{2}$/);
    expect(Number(shown)).not.toBe(1);
    await expect(field(page, 'value')).toHaveValue(String(Number(shown)));
    // It stays where it is.
    const seen = await watchKnob(page, 300);
    expect(new Set(seen).size).toBe(1);
  });
});
