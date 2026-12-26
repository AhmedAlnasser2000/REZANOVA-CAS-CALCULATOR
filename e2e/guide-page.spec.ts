// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, test, type Page } from '@playwright/test';
import { getMathFieldLatex, openTab, setMathFieldLatex } from './helpers';

async function guide(page: Page) {
  await openTab(page, 'Guide');
  await expect(page.getByTestId('guide-page')).toBeVisible();
}

async function find(page: Page, query: string, title: string) {
  await page.getByTestId('guide-route-search').click();
  await page.locator('.guide-search-input').fill(query);
  await page.locator('button.guide-entry').filter({ hasText: title }).first().click();
  await expect(page.locator('.guide-panel-header h2')).toHaveText(title);
}

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('new-equation-page')).toBeVisible();
});

test('two paths, search return, symbol commands and diagnostic routes', async ({ page }) => {
  await guide(page);
  const main = page.getByTestId('guide-page-main');
  await expect(main.getByRole('heading',{name:'Use REZANOVA'})).toBeVisible();
  await expect(main.getByRole('heading',{name:'Explore Mathematics'})).toBeVisible();
  await main.locator('button.guide-entry').filter({hasText:'Logic and sets'}).click();
  await main.locator('button.guide-entry').filter({hasText:'Logic and quantifiers'}).click();
  for (const key of ['positive', 'witness']) {
    await expect(main.locator('[data-section="' + key + '"]')).toContainText('Open in New Tab');
  }
  await find(page,'A slash fraction followed by more items','Understand an input message');
  await expect(main.locator('[data-section="grouping"]')).toBeFocused();
  const group = main.locator('[data-section="grouping"]');
  await expect(group.locator('details')).toHaveAttribute('open','');
  await expect(group.getByText('A slash fraction followed by more items')).toBeVisible();
  await main.getByText('← Back').click();
  await expect(main.locator('.guide-search-input')).toHaveValue('A slash fraction followed by more items');
  await page.getByTestId('guide-route-symbols').click();
  await main.locator('.guide-search-input').fill('\\forall');
  await main.locator('.guide-symbol').filter({hasText:'For all real values'}).first().click();
  await expect(main.locator('.guide-panel-header h2')).toHaveText('Logic and quantifiers');
});

test('bookmarks and last article survive restart on a phone', async ({ page }) => {
  await page.setViewportSize({width:360,height:780});
  await guide(page);
  await find(page,'parameter','Unknowns, parameters and assumptions');
  await page.getByRole('button',{name:'Bookmark',exact:true}).click();
  await page.locator('nav button').filter({hasText:'Why does the answer split?'}).click();
  await page.reload();
  await guide(page);
  const main = page.getByTestId('guide-page-main');
  await expect(main.locator('.guide-panel-header h2')).toHaveText('Unknowns, parameters and assumptions');
  await expect.poll(() => main.evaluate(el => el.scrollTop)).toBeGreaterThan(0);
  expect(await main.evaluate(el => el.scrollWidth-el.clientWidth)).toBeLessThanOrEqual(2);
  await page.getByTestId('guide-route-home').click();
  await expect(main.getByRole('heading',{name:'Bookmarks'})).toBeVisible();
  page.once('dialog', dialog => dialog.accept());
  await page.getByRole('button',{name:'Clear reading data'}).click();
  await expect(main.getByRole('heading',{name:'Bookmarks'})).toHaveCount(0);
});

test('a worked problem opened from the Guide preserves the Equation tab in use', async ({ page }) => {
  await setMathFieldLatex(page,'x=7','new-equation-row-1');
  await guide(page);
  await find(page,'New Equation','New Equation');
  await page.getByText('Open in New Tab').first().click();
  const tabs = page.locator('.workspace-tab[data-workspace-kind="new-equation"]');
  await expect(tabs).toHaveCount(2);
  await expect(page.getByTestId('new-equation-answer')).toHaveCount(0);
  await page.getByRole('button',{name:'Solve',exact:true}).click();
  await expect(page.getByTestId('new-equation-answer')).toHaveAttribute('data-checked','yes');
  await tabs.first().getByRole('tab').click();
  expect(await getMathFieldLatex(page,'new-equation-row-1')).toContain('7');
});

test('drafts kept before the tabs were open as tabs, and an example opens beside them', async ({ page }) => {
  // Before the app starts, as an older version left this browser.
  await page.addInitScript(() => {
    for (const key of Object.keys(localStorage)) if (key.startsWith('rezanova.tabs.')) localStorage.removeItem(key);
    localStorage.setItem('rezanova.new-integration.drafts.v2',JSON.stringify([
      {title:'Keep this',draft:{source:'\\int x\\,dx',limits:{work:1000,allocation:1000}}},
    ]));
  });
  await page.reload();
  await guide(page);
  await find(page,'Reverse the power rule','Enter an indefinite integral');
  await page.locator('[data-section="power"]').getByText('Open in New Tab').click();
  const tabs = page.locator('.workspace-tab[data-workspace-kind="new-integration"]');
  await expect(tabs).toHaveCount(2);
  await expect(page.getByTestId('new-integration-editor')).toBeVisible();
  await expect(page.getByTestId('integration-result')).toHaveCount(0);
  await page.getByRole('button',{name:'Integrate',exact:true}).click();
  await expect(page.getByTestId('integration-result')).toHaveAttribute('data-checked','yes');
  await tabs.first().getByRole('tab').click();
  expect(await getMathFieldLatex(page,'new-integration-editor')).not.toContain('^');
  await expect(tabs.first()).toContainText('Keep this');
});

test.describe('installed Guide', () => {
  test.use({ serviceWorkers:'allow' });
  test('loads the reference and opens a slider graph offline', async ({page,context}) => {
    await page.waitForFunction(() => navigator.serviceWorker.controller !== null, null, {timeout:60000});
    await context.setOffline(true);
    await page.reload();
    await guide(page);
    await find(page,'From two crossings','Draw a graph and vary a parameter');
    await expect(page.locator('.guide-figure svg')).toBeVisible();
    await page.locator('[data-section="parabola"]').getByText('Open in New Tab').click();
    await expect(page.getByTestId('graph-page')).toBeVisible();
    await expect(page.getByRole('slider',{name:'a slider'})).toHaveValue('2');
  });
});

test('the message of a refused example leads to its section through the search', async ({ page }, info) => {
  await guide(page);
  await find(page, 'When the method cannot decide', 'Fix an Integration request');
  await page.getByText('Open in New Tab').click();
  await page.getByRole('button', {name:'Integrate', exact:true}).click();
  const result = page.getByTestId('integration-result');
  await expect(result.getByRole('alert')).toContainText('independent exponential families');
  await result.screenshot({path:info.outputPath('unsupported.png')});
  await expect(result).toContainText('Unsupported structure');
  await guide(page);
  await find(page, 'Unsupported structure', 'Fix an Integration request');
  await expect(page.locator('[data-section="syntax"]')).toBeFocused();
});

test('the original exclusions remain visible after solving a Guide example', async ({page}, info) => {
  await guide(page);
  await find(page,'Can cancellation recover a missing point?', 'Polynomials, roots and transcendental equations');
  await page.locator('[data-section="exclusion"]').getByText('Open in New Tab').click();
  await page.getByRole('button', {name:'Solve', exact:true}).click();
  const answer = page.getByTestId('new-equation-answer');
  await expect(answer).toHaveAttribute('data-checked','yes');
  await answer.getByText('Conditions used').click();
  await answer.screenshot({path:info.outputPath('conditions.png')});
});

test('deep search opens the explanation and restores it after Back and reload', async ({page}) => {
  await page.setViewportSize({width:360, height:800});
  await guide(page);
  await expect(page.locator('.app-page--guide > header')).toHaveCount(0);
  await find(page,'sign-invariant decomposition','Systems, inequalities and regions');
  const details = page.locator('details[data-section="projection"]');
  await expect(details).toHaveAttribute('open','');
  await expect(details).toBeFocused();
  await page.getByTestId('guide-route-symbols').click();
  await page.getByText('← Back').click();
  await expect(details).toHaveAttribute('open','');
  await page.reload();
  await guide(page);
  await expect(details).toHaveAttribute('open','');
  await details.locator('summary').click();
  await expect(details).not.toHaveAttribute('open','');
});

test('a declaration example carries the guard and its separate where field', async ({page}) => {
  await guide(page);
  await find(page,'Two ordered parameters','Declare a name or a constant');
  await page.locator('[data-section="ordered"]').getByText('Open in New Tab').click();
  await expect(page.getByLabel('Row 1 kind')).toHaveAttribute('value', 'param');
  await expect(page.getByLabel('Remove the where of row 1')).toBeVisible();
  await page.getByRole('button',{name:'Solve',exact:true}).click();
  await expect(page.getByTestId('new-equation-answer')).toHaveAttribute('data-checked','yes');
});
