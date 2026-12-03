import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { describe, it } from 'node:test';
import {
  DEFAULT_MAX_LINES,
  FROZEN_BASELINE_ENTRIES,
  TEST_MAX_LINES,
  baselineCapForLines,
  countCodeLinesInText,
  defaultMaxLinesForPath,
  updateBaseline,
  validateFileSizes,
} from './file-sizes-core.mjs';

function makeRoot() {
  const rootDir = mkdtempSync(path.join(tmpdir(), 'calcwiz-file-sizes-'));
  mkdirSync(path.join(rootDir, 'src'), { recursive: true });
  mkdirSync(path.join(rootDir, 'tools'), { recursive: true });
  return rootDir;
}

function writeFile(rootDir, repoPath, text) {
  const fullPath = path.join(rootDir, repoPath);
  mkdirSync(path.dirname(fullPath), { recursive: true });
  writeFileSync(fullPath, text);
}

function fileWithLines(lineCount) {
  return `${Array.from({ length: lineCount }, (_, index) => `const line${index} = ${index};`).join('\n')}\n`;
}

describe('file-size ratchet validation', () => {
  it('accepts the committed repo state against the committed baseline', () => {
    const result = validateFileSizes();

    assert.ok(result.files > 0);
    assert.ok(result.baselineEntries > 0);
  });

  it('accepts files at or under the default cap without a baseline entry', () => {
    const rootDir = makeRoot();
    writeFile(rootDir, 'src/small.ts', fileWithLines(DEFAULT_MAX_LINES));

    const result = validateFileSizes({ rootDir, baseline: {} });
    assert.equal(result.files, 1);
  });

  it('rejects a file over the default cap with no baseline entry', () => {
    const rootDir = makeRoot();
    writeFile(rootDir, 'src/grown.ts', fileWithLines(DEFAULT_MAX_LINES + 1));

    assert.throws(
      () => validateFileSizes({ rootDir, baseline: {} }),
      /src\/grown\.ts has 1301 code lines \(1301 lines in total\), exceeding its cap of 1300/,
    );
  });

  it('applies the caps to the Rust core in crates/, ignoring its build output', () => {
    const rootDir = makeRoot();
    writeFile(rootDir, 'crates/rezanova-bigint/src/lib.rs', fileWithLines(DEFAULT_MAX_LINES));
    writeFile(rootDir, 'crates/rezanova-bigint/tests/big.rs', fileWithLines(TEST_MAX_LINES));
    writeFile(rootDir, 'crates/target/debug/build/generated.rs', fileWithLines(DEFAULT_MAX_LINES * 3));
    assert.equal(validateFileSizes({ rootDir, baseline: {} }).files, 2);

    writeFile(rootDir, 'crates/rezanova-bigint/src/grown.rs', fileWithLines(DEFAULT_MAX_LINES + 1));
    assert.throws(
      () => validateFileSizes({ rootDir, baseline: {} }),
      /crates\/rezanova-bigint\/src\/grown\.rs has 1301 code lines \(1301 lines in total\), exceeding its cap of 1300/,
    );
    assert.equal(defaultMaxLinesForPath('crates/rezanova-bigint/tests/big.rs'), TEST_MAX_LINES);
    assert.equal(defaultMaxLinesForPath('crates/rezanova-bigint/src/lib.rs'), DEFAULT_MAX_LINES);
  });

  it('allows test files up to 1500 code lines while retaining the production cap', () => {
    const rootDir = makeRoot();
    writeFile(rootDir, 'src/large.test.ts', fileWithLines(TEST_MAX_LINES));
    writeFile(rootDir, 'src/large.ui.test.tsx', fileWithLines(TEST_MAX_LINES));
    writeFile(rootDir, 'src/widget.spec.ts', fileWithLines(TEST_MAX_LINES));
    writeFile(rootDir, 'src/__tests__/fixture.ts', fileWithLines(TEST_MAX_LINES));
    writeFile(rootDir, 'src/production.ts', fileWithLines(DEFAULT_MAX_LINES));

    assert.equal(validateFileSizes({ rootDir, baseline: {} }).files, 5);
    assert.equal(defaultMaxLinesForPath('src/large.test.ts'), TEST_MAX_LINES);
    assert.equal(defaultMaxLinesForPath('src/production.ts'), DEFAULT_MAX_LINES);

    writeFile(rootDir, 'src/large.test.ts', fileWithLines(TEST_MAX_LINES + 1));
    assert.throws(
      () => validateFileSizes({ rootDir, baseline: {} }),
      /src\/large\.test\.ts has 1501 code lines \(1501 lines in total\), exceeding its cap of 1500/,
    );
  });

  it('accepts a large file within its baseline cap and rejects it over the cap', () => {
    const rootDir = makeRoot();
    writeFile(rootDir, 'src/big.ts', fileWithLines(2000));

    const baseline = { 'src/big.ts': 2000 };
    assert.equal(validateFileSizes({ rootDir, baseline }).files, 1);

    writeFile(rootDir, 'src/big.ts', fileWithLines(2001));
    assert.throws(
      () => validateFileSizes({ rootDir, baseline }),
      /src\/big\.ts has 2001 code lines \(2001 lines in total\), exceeding its cap of 2000/,
    );
  });

  it('rejects stale baseline entries for deleted files', () => {
    const rootDir = makeRoot();
    writeFile(rootDir, 'src/kept.ts', fileWithLines(10));

    assert.throws(
      () => validateFileSizes({ rootDir, baseline: { 'src/gone.ts': 1500 } }),
      /lists "src\/gone\.ts" but that file does not exist/,
    );
  });

  it('ignores golden corpus and generated catalog files', () => {
    const rootDir = makeRoot();
    writeFile(rootDir, 'src/lib/__golden__/corpus.ts', fileWithLines(5000));
    writeFile(rootDir, 'src/lib/labs/generated-catalog.ts', fileWithLines(5000));
    writeFile(rootDir, 'src/ok.ts', fileWithLines(10));

    const result = validateFileSizes({ rootDir, baseline: {} });
    assert.equal(result.files, 1);
  });

  it('update lowers caps when files shrink and never raises them', () => {
    const rootDir = makeRoot();
    writeFile(rootDir, 'src/shrunk.ts', fileWithLines(1400));
    writeFile(rootDir, 'src/grown.ts', fileWithLines(3000));

    const previous = {
      'src/shrunk.ts': 2500,
      'src/grown.ts': 2000,
    };

    const result = updateBaseline({ rootDir, baseline: previous, write: false });

    assert.equal(result.baseline['src/shrunk.ts'], baselineCapForLines(1400));
    assert.equal(result.baseline['src/grown.ts'], 2000);
    assert.equal(result.lowered, 1);
  });

  it('update removes entries for deleted files and files back under the default cap', () => {
    const rootDir = makeRoot();
    writeFile(rootDir, 'src/now-small.ts', fileWithLines(100));

    const previous = {
      'src/now-small.ts': 1400,
      'src/deleted.ts': 1500,
    };

    const result = updateBaseline({ rootDir, baseline: previous, write: false });

    assert.deepEqual(result.baseline, {});
    assert.equal(result.removed, 2);
  });

  it('update removes a test baseline entry after it shrinks to the test-file cap', () => {
    const rootDir = makeRoot();
    writeFile(rootDir, 'src/now-small.test.ts', fileWithLines(TEST_MAX_LINES));

    const result = updateBaseline({
      rootDir,
      baseline: { 'src/now-small.test.ts': 1800 },
      write: false,
    });

    assert.deepEqual(result.baseline, {});
    assert.equal(result.removed, 1);
  });

  it('counts only TypeScript code lines: comments, JSDoc and blank lines never count', () => {
    const source = [
      '// a line comment',
      '/**',
      ' * JSDoc is a comment too.',
      ' */',
      'export const a = 1; // a trailing comment: the line counts once',
      '',
      '/* a block',
      '   comment */',
      "const url = 'https://example.com/* not a comment */';",
      'const template = `line one',
      '// inside a template literal, so code',
      '`;',
      'const pattern = /\\/\\/ in a regex/u;',
      '   ',
    ].join('\n');
    assert.equal(countCodeLinesInText(source, 'src/sample.ts'), 6);
  });

  it('counts only TSX code lines: JSX comments do not count, visible JSX text does', () => {
    const source = [
      'export function View() {',
      '  return (',
      '    <div>',
      '      {/* a JSX comment */}',
      '      Visible text',
      '',
      '    </div>',
      '  );',
      '}',
    ].join('\n');
    assert.equal(countCodeLinesInText(source, 'src/View.tsx'), 7);
  });

  it('counts only Rust code lines: doc, line and nested block comments never count', () => {
    const source = [
      '//! Crate documentation.',
      '/// Item documentation.',
      'fn main() {',
      '    /* outer /* nested */ still a comment */',
      '    let raw = r#"// not a comment "quoted" "#;',
      '    let text = "/* also not a comment */";',
      "    let quote = '\"';",
      "    let bytes = b\"// bytes\";",
      '}',
      '',
      "fn first<'a>(x: &'a str) -> &'a str { x } // a lifetime, then a comment",
      'const MULTI: &str = "first',
      '// second line of a string";',
    ].join('\n');
    assert.equal(countCodeLinesInText(source, 'crates/sample/src/lib.rs'), 9);
  });

  it('lets comments and blank lines exceed the cap without failing', () => {
    const rootDir = makeRoot();
    const padding = Array.from({ length: 500 }, (_, index) => (index % 2 === 0 ? '// note' : '')).join('\n');
    writeFile(rootDir, 'src/commented.ts', `${fileWithLines(DEFAULT_MAX_LINES)}${padding}\n`);
    assert.equal(validateFileSizes({ rootDir, baseline: {} }).files, 1);

    writeFile(rootDir, 'src/commented.ts', `${fileWithLines(DEFAULT_MAX_LINES + 1)}${padding}\n`);
    assert.throws(
      () => validateFileSizes({ rootDir, baseline: {} }),
      /src\/commented\.ts has 1301 code lines \(1801 lines in total\), exceeding its cap of 1300/,
    );
  });

  it('update never lowers or removes a frozen entry while its file exists', () => {
    const rootDir = makeRoot();
    const frozen = 'src/AppMain.tsx';
    assert.ok(FROZEN_BASELINE_ENTRIES.has(frozen));
    writeFile(rootDir, frozen, fileWithLines(100));
    writeFile(rootDir, 'src/other.ts', fileWithLines(1400));

    const result = updateBaseline({
      rootDir,
      baseline: { [frozen]: 3304, 'src/other.ts': 2000, 'src/app/logic/appFlowHandlers.ts': 1342 },
      write: false,
    });

    assert.equal(result.baseline[frozen], 3304);
    assert.equal(result.baseline['src/other.ts'], 1400);
    assert.equal(result.baseline['src/app/logic/appFlowHandlers.ts'], undefined);
    assert.equal(result.lowered, 1);
    assert.equal(result.removed, 1);
  });
});
