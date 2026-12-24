// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { HISTORY_CANONICAL_CLEANUP_NOTICE } from '../app-state/result-cleanup-notice';
import { MESSAGE_LINKS } from './coverage';
import { messageRoute } from './message-route';

/** A routed message whose text lives outside the component that draws it: the file that draws it. */
const EXPLAIN_DRAWN_BY: Record<string, string> = {
  'src/app/runtime/useNewEquationRuntime.ts': 'src/app/new-equation/NewEquationPage.tsx',
  'src/lib/new-equation/rows.ts': 'src/app/new-equation/NewEquationPage.tsx',
  'crates/rezanova-equation/src/new_equation/rows.rs': 'src/app/new-equation/NewEquationPage.tsx',
  'crates/rezanova-contract/src/document.rs': 'src/app/new-equation/NewEquationAnswer.tsx',
  'src/app/runtime/useNewIntegrationRuntime.ts': 'src/app/new-integration/NewIntegrationPage.tsx',
  'src/lib/calculus/new-integration/engine.ts': 'src/app/new-integration/NewIntegrationPage.tsx',
  'src/lib/calculus/new-integration/runtime.ts': 'src/app/new-integration/NewIntegrationPage.tsx',
  'crates/rezanova-integration-wasm/src/lib.rs': 'src/app/new-integration/NewIntegrationPage.tsx',
  'crates/rezanova-integration-wasm/src/page/mod.rs': 'src/app/new-integration/NewIntegrationPage.tsx',
  'src/lib/notebook/media/image.ts': 'src/app/shell/notebook/canvas/NotebookRichCanvas.tsx',
  'src/lib/app-state/history-retirement-wipe.ts': 'src/AppMain.tsx',
  'src/lib/workspaces/availability.ts': 'src/app/shell/WorkspaceTabs.tsx',
  'src/app/graphing/graph-complex-status.ts': 'src/app/graphing/GraphComplexViewport.tsx',
};

/** Routed messages built at run time, never written whole: the builder file and what it builds. */
const BUILT_AT_RUN_TIME: Record<string, { builder: string; drawnBy: string; sample: string }> = {
  'incompatible History records were removed.': {
    builder: 'src/lib/app-state/result-cleanup-notice.ts', drawnBy: 'src/AppMain.tsx', sample: HISTORY_CANONICAL_CLEANUP_NOTICE(3) },
  'incompatible History record was removed.': {
    builder: 'src/lib/app-state/result-cleanup-notice.ts', drawnBy: 'src/AppMain.tsx', sample: HISTORY_CANONICAL_CLEANUP_NOTICE(1) },
};

/** Drawing files that show a routed message without an Explain link, and why. */
const EXPLAIN_EXEMPT: Record<string, string> = {
  'src/app/shell/WorkspaceTabs.tsx': 'The Menu shows "Unavailable: being rebuilt" on a greyed-out item; a link inside a menu item breaks the Menu’s keys (owner, GUIDE7). The Guide’s search finds the sign.',
  'src/app/shell/notebook/canvas/NotebookParagraphControls.tsx': 'The indentation message is only the tooltip of the ribbon’s indent buttons; a link would have to join the ribbon and come and go with the selection. The Guide’s search finds it.',
};

const sources = execFileSync('git', ['ls-files', 'src', 'crates'], { encoding: 'utf8' }).trim().split('\n')
  .filter(file => /\.(ts|tsx|rs)$/u.test(file) && !/\.test\.|_tests\.rs$|\/tests\/|vectors\.rs$|^src\/lib\/guide\//u.test(file));
const text = new Map(sources.map(file => [file, readFileSync(file, 'utf8')]));

/** True when the drawing file offers the route: the shared Explain link, or a Guide link to the same section. */
function offersRoute(file: string, path: string) {
  const [article, section] = path.split('/');
  const source = text.get(file) ?? readFileSync(file, 'utf8');
  return source.includes('<GuideExplain') || source.includes(`<GuideLink article="${article}" section="${section}"`);
}

it('offers an Explain link wherever a routed message is drawn', () => {
  const missing: string[] = [];
  for (const [message, path] of MESSAGE_LINKS) {
    const built = BUILT_AT_RUN_TIME[message];
    const files = built ? [built.drawnBy] : sources.filter(file => text.get(file)!.includes(message));
    expect(files.length, message).toBeGreaterThan(0);
    for (const file of files) {
      const drawing = EXPLAIN_DRAWN_BY[file] ?? file;
      if (!EXPLAIN_EXEMPT[drawing] && !offersRoute(drawing, path)) missing.push(`${drawing}: ${message}`);
    }
  }
  expect(missing).toEqual([]);
});

it('routes the messages built at run time from what their builders produce', () => {
  for (const [message, { builder, sample }] of Object.entries(BUILT_AT_RUN_TIME)) {
    expect(text.get(builder), builder).toBeDefined();
    const path = MESSAGE_LINKS.find(link => link[0] === message)![1];
    const route = messageRoute(sample, 'shell');
    expect(route && `${route.article}/${route.section}`, sample).toBe(path);
  }
});

it('keeps no stale entry in the drawing and exemption lists', () => {
  const routed = (file: string) => MESSAGE_LINKS.some(([message]) => text.get(file)?.includes(message));
  for (const file of Object.keys(EXPLAIN_DRAWN_BY)) expect(routed(file), file).toBe(true);
  for (const file of Object.keys(EXPLAIN_EXEMPT)) {
    const drawsOne = routed(file) || Object.entries(EXPLAIN_DRAWN_BY).some(([source, drawing]) => drawing === file && routed(source));
    expect(drawsOne, file).toBe(true);
  }
});
