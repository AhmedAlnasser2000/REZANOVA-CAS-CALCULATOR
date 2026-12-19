// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { test, expect, type Page } from '@playwright/test';
import { openPageFromTabMenu } from './helpers';

// GUIDE6: the Notebook, History and Settings reference. This spec was written without a browser at hand
// (the authoring environment blocks browser downloads), so its first owner run also checks the spec itself.
// Screenshots are attached for the visual look-over the repository's verification policy asks for.

const ARTICLES = [
  'Build a mathematical notebook', 'Format text and paragraphs', 'Lay out pages and pictures',
  'Save and recover a notebook', 'Choose an export format', 'Where did my result go?',
  'Adjust appearance and defaults', 'Notebook preferences',
];

async function openGuide(page: Page) {
  const tab = page.locator('.workspace-tab[data-workspace-kind="guide-page"] [role="tab"]').first();
  if (await tab.count()) await tab.click();
  else await openPageFromTabMenu(page, 'Open Guide Page');
}

async function article(page: Page, query: string, title: string) {
  await openGuide(page);
  await page.getByTestId('guide-route-search').click();
  await page.locator('.guide-search-input').fill(query);
  await page.locator('button.guide-entry').filter({ hasText: title }).first().click();
  await expect(page.locator('.guide-panel-header h2')).toHaveText(title);
}

async function attach(page: Page, name: string) {
  const path = test.info().outputPath(`${name}.png`);
  await page.screenshot({ path, fullPage: true });
  await test.info().attach(name, { path, contentType: 'image/png' });
}

async function openBlankNotebook(page: Page) {
  await page.getByTestId('workspace-tab-add-menu').click();
  await page.getByRole('menuitem', { name: 'New Notebook' }).click();
  await expect(page.getByLabel('Notebook rich document')).toBeVisible();
}

test('every GUIDE6 article opens from search and reads without overflow on a phone', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await page.goto('/');
  for (const title of ARTICLES) {
    await article(page, title, title);
    await page.locator('details[data-section]').evaluateAll(elements => elements.forEach(e => { (e as HTMLDetailsElement).open = true; }));
    await page.locator('.guide-section details').evaluateAll(elements => elements.forEach(e => { (e as HTMLDetailsElement).open = true; }));
    await expect(page.locator('.katex-error')).toHaveCount(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), title).toBe(true);
    const overflow = await page.locator('.guide-math')
      .evaluateAll(elements => elements.filter(e => e.scrollWidth > e.clientWidth + 2).map(e => e.textContent));
    expect(overflow, title).toEqual([]);
    await attach(page, 'phone-' + title.toLowerCase().replaceAll(/[^a-z]+/gu, '-'));
  }
});

test('messages the pages show lead to the section that explains them', async ({ page }) => {
  await page.goto('/');
  for (const [message, title, section] of [
    ['Save failed', 'Save and recover a notebook', 'failures'],
    ['Notebook record needs recovery', 'Save and recover a notebook', 'failures'],
    ['Portable Notebook packages are available in the desktop app', 'Choose an export format', 'package'],
    ['Running matter exceeds the current margin band', 'Lay out pages and pictures', 'running'],
    ['History was cleared when Equation was upgraded.', 'Where did my result go?', 'notices'],
    ['Editor crashed.', 'Adjust appearance and defaults', 'runtime'],
  ]) {
    await article(page, message, title);
    await expect(page.locator(`[data-section="${section}"]`), message).toBeFocused();
  }
  // The optional explanation opens when a search matches its title.
  await article(page, 'Power and root style', 'Adjust appearance and defaults');
  const roots = page.locator('details[data-section="roots"]');
  await expect(roots).toHaveAttribute('open', '');
  await expect(roots.locator('.guide-math')).toBeVisible();
  await expect(page.locator('.katex-error')).toHaveCount(0);
  await attach(page, 'settings-roots-explanation');
});

test('Settings and History open their own Guide sections', async ({ page }) => {
  await page.goto('/');
  await openPageFromTabMenu(page, 'Open Settings Page');
  const settings = page.getByTestId('settings-page');
  await settings.getByRole('button', { name: 'Open in Guide' }).click();
  await expect(page.locator('.guide-panel-header h2')).toHaveText('Adjust appearance and defaults');
  await expect(page.locator('[data-section="general"]')).toBeVisible();

  await page.locator('.workspace-tab[data-workspace-kind="settings"] [role="tab"]').first().click();
  await settings.getByTestId('settings-category-notebook').click();
  await settings.getByRole('button', { name: 'Open in Guide' }).click();
  await expect(page.locator('.guide-panel-header h2')).toHaveText('Notebook preferences');

  await openPageFromTabMenu(page, 'Open History Page');
  const history = page.getByTestId('history-page');
  const historyGuide = history.locator('.history-page-hero').getByRole('button', { name: 'Guide', exact: true });
  // History reads its store first ("Loading History..."); the picture is taken once its header is drawn.
  await expect(historyGuide).toBeVisible();
  await attach(page, 'history-header-with-guide-link');
  await historyGuide.click();
  await expect(page.locator('.guide-panel-header h2')).toHaveText('Where did my result go?');
});

test('the Settings page shows what the Guide says about each category', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.goto('/');
  await openPageFromTabMenu(page, 'Open Settings Page');
  const settings = page.getByTestId('settings-page');
  const active = settings.getByTestId('settings-active-category');

  await expect(active).toContainText('All engines operational');
  await expect(active.getByRole('switch', { name: 'History Enabled' })).toBeVisible();
  await expect(active.getByRole('switch', { name: 'Detailed Facts' })).toBeVisible();
  await attach(page, 'settings-general');

  await settings.getByTestId('settings-category-math').click();
  const preview = settings.getByTestId('settings-symbolic-preview-result');
  await expect(preview).toContainText('Preview Input');
  await expect(preview).toContainText('Previewing');
  await attach(page, 'settings-math');
  await active.getByRole('button', { name: 'Prefer Roots', exact: true }).click();
  await expect(preview).toContainText('Previewing a flattened radical form when it is safe.');
  await active.getByRole('switch', { name: 'Flatten Nested Roots When Safe' }).locator('xpath=..').click();
  await expect(preview).toContainText('Previewing a nested-radical form without flattening.');
  await attach(page, 'settings-math-nested-roots');

  await settings.getByTestId('settings-category-runtime').click();
  await expect(active).toContainText('Save Calculator Memory');
  await expect(active).toContainText('Autosave Mode');
  await attach(page, 'settings-runtime');

  await settings.getByTestId('settings-category-notebook').click();
  for (const label of ['Default view', 'Initial Outline', 'Initial Inspector', 'Left rail default', 'Autosave delay',
    'Periodic versions', 'New object placement', 'Retained versions', 'Default image width', 'Default scope']) {
    await expect(active.getByText(label, { exact: true }).first(), label).toBeVisible();
  }
  await attach(page, 'settings-notebook');

  await settings.getByTestId('settings-category-privacy').click();
  await expect(active).toContainText('History Page Notation');
  await expect(active.getByRole('button', { name: 'Reset History' })).toBeVisible();
  await attach(page, 'settings-privacy');

  await settings.getByTestId('settings-category-language').click();
  await expect(active).toContainText('English');
  await attach(page, 'settings-language');
});

test('History is empty in a fresh profile and refuses nothing silently', async ({ page }) => {
  await page.goto('/');
  await openPageFromTabMenu(page, 'Open History Page');
  const history = page.getByTestId('history-page');
  await expect(history).toContainText('No stored history yet.');
  await expect(history.getByRole('checkbox', { name: 'Select visible entries' })).toBeVisible();
  await expect(history.getByRole('button', { name: 'Delete Selected' })).toBeDisabled();
  await expect(history.getByPlaceholder('Search history...')).toBeVisible();
  await attach(page, 'history-empty');
});

test('the Notebook ribbon, File dialog and library match the Guide', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.goto('/');
  await openBlankNotebook(page);
  const tabs = page.getByRole('tablist', { name: 'Notebook ribbon tabs' });
  const toolbar = page.getByLabel('Notebook formatting toolbar');

  // Home: the groups and controls that Format text and paragraphs names, and no Find.
  for (const group of ['Font', 'Paragraph', 'Styles', 'Edit']) await expect(toolbar.getByRole('region', { name: group })).toBeVisible();
  for (const name of ['Bold', 'Italic', 'Strikethrough', 'Underline', 'Bullet list', 'Numbered list', 'Align left',
    'Justify', 'Line and paragraph spacing', 'Undo', 'Redo']) {
    // A button whose state the app adds to its name ("Line and paragraph spacing: Default") still starts with it.
    const label = new RegExp(`^${name}(?::|$)`, 'u');
    await expect(toolbar.getByRole('button', { name: label }).first(), name).toBeVisible();
  }
  await expect(toolbar.getByRole('button', { name: /^Find/u })).toHaveCount(0);
  await attach(page, 'notebook-home');

  // Insert: evidence is a read-only placeholder.
  await tabs.getByRole('tab', { name: 'Insert' }).click();
  await toolbar.getByRole('button', { name: 'Insert evidence' }).click();
  const evidence = page.getByTestId('notebook-evidence-node');
  await expect(evidence).toBeVisible();
  await expect(evidence.locator('input, textarea, [contenteditable="true"]')).toHaveCount(0);
  await attach(page, 'notebook-evidence-placeholder');

  // Layout: paper, margins, header and footer, page break, Print and Draft.
  await tabs.getByRole('tab', { name: 'Layout' }).click();
  await expect(toolbar.getByLabel('Paper size')).toHaveValue('a4');
  await expect(toolbar.getByRole('button', { name: 'Insert page break' })).toBeVisible();
  await expect(toolbar.getByRole('button', { name: 'Header, footer, and page numbering' })).toBeVisible();
  await attach(page, 'notebook-layout');

  // File: the four views, the retention line, and the desktop-only package buttons.
  await page.getByRole('button', { name: 'File', exact: true }).click();
  const backstage = page.getByRole('dialog', { name: 'Notebook File' });
  await expect(backstage).toBeVisible();
  await backstage.getByRole('button', { name: 'File', exact: true }).click();
  await expect(backstage.getByRole('button', { name: /Print \/ Save as PDF/u })).toBeVisible();
  await expect(backstage.getByRole('button', { name: /Export Word/u })).toBeVisible();
  await expect(backstage.getByRole('button', { name: /Export Web package/u })).toBeVisible();
  await expect(backstage.getByRole('button', { name: /Save portable Notebook/u })).toBeDisabled();
  await expect(backstage.getByRole('button', { name: /Import \.cwiznb/u })).toBeDisabled();
  await attach(page, 'notebook-file');
  await backstage.getByRole('button', { name: 'Version History', exact: true }).click();
  await expect(backstage).toContainText('Up to 50 snapshots from the last 30 days are retained locally.');
  await attach(page, 'notebook-version-history');
  await backstage.getByRole('button', { name: 'Trash', exact: true }).click();
  await expect(backstage).toContainText('Trash is empty.');
  await backstage.getByRole('button', { name: 'Close Notebook File' }).click();
});

test('Settings and the Notebook ribbon stay reachable on a touch phone', async ({ browser }) => {
  const context = await browser.newContext({ viewport: { width: 360, height: 800 }, hasTouch: true, isMobile: true });
  try {
    const page = await context.newPage();
    await page.goto('http://127.0.0.1:4173/');
    await openPageFromTabMenu(page, 'Open Settings Page');
    const settings = page.getByTestId('settings-page');
    await settings.getByTestId('settings-category-notebook').click();
    await expect(settings.getByTestId('settings-active-category')).toContainText('Autosave delay');
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    await attach(page, 'touch-settings-notebook');

    // Every choice of every category shows its whole label: a row of choices too wide for the phone wraps
    // instead of clipping (found by this spec's first run: "Moderate" ran into "Wide", "Behind" read "Behin").
    for (const category of ['general', 'display', 'math', 'runtime', 'notebook', 'equation', 'graphing', 'privacy', 'language']) {
      await settings.getByTestId(`settings-category-${category}`).click();
      const clipped = await settings.getByTestId('settings-active-category').evaluate((root) => Array.from(
        root.querySelectorAll<HTMLElement>('.settings-page-segmented button'),
        (button) => (button.scrollWidth > button.clientWidth + 1 ? button.textContent?.trim() : null),
      ).filter(Boolean));
      expect(clipped, category).toEqual([]);
    }

    await openBlankNotebook(page);
    await expect(page.getByRole('tablist', { name: 'Notebook ribbon tabs' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'File', exact: true })).toBeVisible();
    await attach(page, 'touch-notebook');
  } finally { await context.close(); }
});
