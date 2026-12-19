// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { test, expect, type Page } from '@playwright/test';
import { openPageFromTabMenu, setMathFieldLatex } from './helpers';

test.use({launchOptions:{args:['--enable-unsafe-swiftshader']}});

async function article(page: Page, query: string, title: string) {
  const tab=page.locator('.workspace-tab[data-workspace-kind="guide-page"] [role="tab"]').first();
  if(await tab.count()) await tab.click();
  else await openPageFromTabMenu(page,'Open Guide Page');
  await page.getByTestId('guide-route-search').click();
  await page.locator('.guide-search-input').fill(query);
  await page.locator('button.guide-entry').filter({hasText:title}).first().click();
  await expect(page.locator('.guide-panel-header h2')).toHaveText(title);
}

async function launch(page: Page, id: string) {
  await page.locator(`[data-section="${id}"]`).getByText('Open in New Tab').click();
}

test('new Graphing examples open as independent scenes with visible geometry',async({page},info)=>{
  await page.goto('/');
  const cases=[
    ['points','Three observations','Draw a graph and vary a parameter'],
    ['jump','A jump has two','Curves, regions and piecewise functions'],
    ['region','Keep the upper boundary','Curves, regions and piecewise functions'],
    ['cuts','A cut is different','See a complex function'],
    ['complex-roots','Two real roots','See a complex function'],
    ['integrand-view','A smooth rational','Trace, analyze and interpret a marker'],
  ];
  for(const [id,query,title] of cases) {
    await article(page,query,title);
    const before=await page.locator('.workspace-tab[data-workspace-kind="graphing"]').count();
    await launch(page,id);
    await expect(page.getByTestId('graph-page')).toBeVisible();
    await expect(page.locator('.workspace-tab[data-workspace-kind="graphing"]')).toHaveCount(before+1);
    await expect(page.locator('.graph-status')).toContainText('Ready');
    if(id==='points') await expect(page.getByTestId('graph-scene-points').locator('circle')).toHaveCount(3);
    if(id==='jump') {
      await page.getByRole('button',{name:'Expand piecewise branches'}).click();
      await expect(page.getByTestId('graph-piecewise-coverage')).toBeVisible();
    }
    if(id==='cuts') {
      await expect(page.getByLabel('Complex mapping visualization')).toHaveAttribute('data-tile-bounds',/./);
      await page.getByRole('button',{name:'2×2 components',exact:true}).click();
      await expect(page.getByRole('button',{name:'2×2 components',exact:true})).toHaveAttribute('aria-pressed','true');
    }
    await page.screenshot({path:info.outputPath(id+'.png'),fullPage:true});
    if(id==='complex-roots') {
      await page.getByRole('button',{name:'Analyze',exact:true}).click();
      await expect(page.getByRole('complementary',{name:'Analyze graph'})).toBeVisible();
      await expect(page.locator('.graph-analyze-status')).not.toHaveClass(/is-loading/);
      await page.screenshot({path:info.outputPath('complex-evidence.png'),fullPage:true});
    }
  }
});

test('new Integration examples show checked results, conditions and full root sums',async({page},info)=>{
  await page.goto('/');
  for(const [id,query,title] of [
    ['chain','Include the chain-rule','Enter an indefinite integral'],
    ['root-sum','A cubic denominator','Read a verified primitive'],
    ['cancelled-pole','Cancellation keeps','Read a verified primitive'],
  ]) {
    await article(page,query,title);await launch(page,id);
    const workspace=page.getByTestId('new-integration-page');
    await workspace.getByRole('button',{name:'Integrate',exact:true}).click();
    const result=workspace.getByTestId('integration-result');
    await expect(result).toHaveAttribute('data-checked','yes');
    await expect(result.getByRole('heading')).toHaveText('Verified antiderivative');
    await result.getByText('Conditions',{exact:true}).click();
    await result.getByText('Verification details',{exact:true}).click();
    if(id==='root-sum') {
      await result.screenshot({path:info.outputPath('root-sum-compact.png')});
      await result.getByRole('button',{name:'Show full formula'}).click();
      await expect(result.getByRole('button',{name:'Show compact formula'})).toBeVisible();
    }
    if(id==='cancelled-pole') {
      await result.getByText('Original condition entries',{exact:true}).click();
      await expect(result.locator('.ni-condition').first()).toContainText('1');
    }
    await result.screenshot({path:info.outputPath(id+'.png')});
  }
});

test('the saved-derivation walkthrough recovers from a different current problem',async({page},info)=>{
  await page.goto('/');
  await article(page,'Recognize the same derivative','Read a verified primitive');
  await launch(page,'rational');
  const workspace=page.getByTestId('new-integration-page');
  const original=String.raw`\int \frac{1}{x^2+1}\,dx`;
  await workspace.getByRole('button',{name:'Integrate',exact:true}).click();
  const save=workspace.getByRole('button',{name:'Export derivation'});
  await expect(save).toBeEnabled();
  const pending=page.waitForEvent('download');await save.click();
  const download=await pending, path=info.outputPath('original.json');await download.saveAs(path);
  await setMathFieldLatex(page,String.raw`\int x^2\,dx`,'new-integration-editor');
  await workspace.getByRole('button',{name:'Verify against current problem'}).click();
  await page.getByTestId('integration-artifact-file').setInputFiles(path);
  await expect(workspace.locator(':scope > p[role="status"]')).toContainText('saved integrand differs');
  await workspace.screenshot({path:info.outputPath('mismatch.png')});
  await setMathFieldLatex(page,original,'new-integration-editor');
  await workspace.getByRole('button',{name:'Verify against current problem'}).click();
  await page.getByTestId('integration-artifact-file').setInputFiles(path);
  await expect(workspace.locator(':scope > p[role="status"]')).toHaveCount(0);
  await expect(workspace.getByTestId('integration-result')).toHaveAttribute('data-checked','yes');
  const count=await page.locator('.workspace-tab[data-workspace-kind="new-integration"]').count();
  await workspace.getByRole('button',{name:'Open saved problem'}).click();
  await page.getByTestId('integration-artifact-file').setInputFiles(path);
  await expect(page.locator('.workspace-tab[data-workspace-kind="new-integration"]')).toHaveCount(count+1);
  await expect(workspace.getByTestId('integration-result')).toHaveAttribute('data-checked','yes');
  await workspace.screenshot({path:info.outputPath('reopened.png')});
});

test('complex 3D explains its limitation and the real surface controls work',async({page},info)=>{
  await page.goto('/');
  await article(page,'Zeros and poles','See a complex function');await launch(page,'complex-map');
  const dimension=page.getByRole('group',{name:'Complex graph dimension',exact:true});
  await dimension.getByRole('button',{name:'3D',exact:true}).click();
  await expect(page.getByText('The 3D Riemann surface view arrives in a later Graphing milestone.')).toBeVisible();
  await dimension.getByRole('button',{name:'2D',exact:true}).click();
  await article(page,'A wave in two directions','Explore a surface in 3D');await launch(page,'wave');
  const controls=page.getByRole('toolbar',{name:'3D view controls'});
  await controls.getByRole('button',{name:'Front',exact:true}).click();
  await controls.getByLabel('3D projection').selectOption('orthographic');
  await controls.getByLabel('Vertical exaggeration').selectOption('2');
  await controls.getByRole('button',{name:'Wireframe',exact:true}).click();
  await expect(controls.getByRole('button',{name:'Wireframe',exact:true})).toHaveAttribute('aria-pressed','true');
  await page.getByRole('button',{name:'Expand surface bounds'}).click();
  await expect(page.getByRole('region',{name:'Surface domain'})).toBeVisible();
  await page.screenshot({path:info.outputPath('surface-controls.png'),fullPage:true});
});

test('every expanded Graphing and Integration article fits on a phone',async({page},info)=>{
  await page.setViewportSize({width:360,height:800});await page.goto('/');
  const failures: Array<{title:string;overflow:Array<string|null>}> = [];
  for(const title of ['Draw a graph and vary a parameter','Curves, regions and piecewise functions',
    'Trace, analyze and interpret a marker','See a complex function','Explore a surface in 3D',
    'Fix a missing or unexpected graph','Enter an indefinite integral','Read a verified primitive',
    'Save, reopen and verify a derivation','Fix an Integration request']) {
    await article(page,title,title);
    await page.locator('details[data-section]').evaluateAll(elements=>elements.forEach(e=>(e as HTMLDetailsElement).open=true));
    await expect(page.locator('.katex-error')).toHaveCount(0);
    expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
    const overflow=await page.locator('.guide-math').evaluateAll(elements=>elements.filter(e=>e.scrollWidth>e.clientWidth+2).map(e=>e.textContent));
    if(overflow.length) failures.push({title,overflow});
  }
  expect(failures).toEqual([]);
  await page.screenshot({path:info.outputPath('phone-guide.png'),fullPage:true});
});

test('the documented surface controls remain accessible on a touch phone',async({browser},info)=>{
  const context=await browser.newContext({viewport:{width:360,height:800},hasTouch:true,isMobile:true});
  try {
    const page=await context.newPage();await page.goto('http://127.0.0.1:4173/');
    await article(page,'A wave in two directions','Explore a surface in 3D');await launch(page,'wave');
    await expect(page.locator('.graph-footer-hint')).toContainText('Drag to orbit');
    await page.getByRole('toolbar',{name:'3D view controls'}).getByRole('button',{name:'Top',exact:true}).click();
    await expect(page.getByRole('button',{name:'Top',exact:true})).toHaveAttribute('aria-pressed','true');
    await page.getByRole('button',{name:'Expand expression rail'}).click();
    await expect(page.getByRole('slider',{name:'a slider'})).toBeVisible();
    await page.screenshot({path:info.outputPath('touch-controls.png'),fullPage:true});
  } finally {await context.close();}
});
