import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { expect, it } from 'vitest';

/**
 * Seam 1, pinned (W0B-1 WIRING1 part 1a): every corpus row read by both Compute Engine and the input binder through
 * this bridge gives the same solver input, apart from differences each named by a rule; the report under
 * docs/architecture/input/seam1-report.md must match this run (`npm run update:input-seam1` rewrites it after review).
 */
it('the bridge reads the corpus as Compute Engine did, every difference named, and the pinned report holds', () => {
  const root = path.resolve(import.meta.dirname, '../../../..');
  const run = spawnSync(process.execPath, [path.join(root, 'node_modules/vite-node/dist/cli.mjs'), 'tools/input-parity/compare.ts'], { cwd: root, encoding: 'utf8' });
  expect(run.stderr.trim()).toBe('');
  expect(run.status).toBe(0);
  expect(run.stdout).toMatch(/0 unexplained/);
}, 120_000);
