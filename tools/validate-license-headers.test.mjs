// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { describe, it } from 'node:test';
import {
  checkCrateLicenseFiles,
  checkFileText,
  headerLines,
  publishesCrate,
  requiresHeader,
  validateLicenseHeaders,
} from './license-headers-core.mjs';

const TS = headerLines('src/a.ts').join('\n');
const PY = headerLines('tools/a.py').join('\n');
// Built at run time, so this file does not carry the very header the check rejects.
const OLD = ['M', 'I', 'T'].join('');

describe('license headers', () => {
  it('accepts the header at the top in each comment style', () => {
    assert.deepEqual(checkFileText('src/a.ts', `${TS}\n\nexport const a = 1;\n`), []);
    assert.deepEqual(checkFileText('crates/x/src/lib.rs', `${TS}\n\n#![forbid(unsafe_code)]\n`), []);
    assert.deepEqual(checkFileText('tools/a.py', `${PY}\n"""Doc."""\n`), []);
  });

  it('accepts the header below a shebang and a first-line test environment', () => {
    assert.deepEqual(checkFileText('tools/a.mjs', `#!/usr/bin/env node\n${TS}\n`), []);
    assert.deepEqual(checkFileText('tools/a.py', `#!/usr/bin/env python3\n${PY}\n`), []);
    assert.deepEqual(checkFileText('src/a.test.ts', `// @vitest-environment jsdom\n${TS}\n`), []);
  });

  it('treats a Rust inner attribute as code, not a shebang', () => {
    const errors = checkFileText('crates/x/src/lib.rs', `#![no_std]\n${TS}\n`);
    assert.equal(errors.length, 1);
    assert.match(errors[0], /below the top/u);
  });

  it('rejects an MIT header, even where no header is required', () => {
    const mit = `// SPDX-License-Identifier: ${OLD}\n// Copyright (c) 2026 Ahmed Faisal Alnasser\n`;
    assert.match(checkFileText('src/a.ts', mit)[0], /MIT license header/u);
    assert.match(checkFileText('playground/a.ts', mit)[0], /MIT license header/u);
    assert.match(checkFileText('tools/a.py', `# SPDX-License-Identifier: ${OLD}\n`)[0], /MIT license header/u);
  });

  it('rejects a missing header, a header lower down and a wrong comment style', () => {
    assert.match(checkFileText('src/a.ts', 'export const a = 1;\n')[0], /no license header/u);
    assert.match(checkFileText('src/a.ts', `import x from 'y';\n${TS}\n`)[0], /below the top/u);
    assert.match(checkFileText('tools/a.py', `${TS}\n`)[0], /not exactly/u);
    assert.match(checkFileText('src/a.ts', '// SPDX-License-Identifier: Apache-2.0\nexport {};\n')[0], /not exactly/u);
  });

  it('needs no header in memory, playground and prototype files, or in non-code files', () => {
    assert.equal(requiresHeader('.memory/a.mjs'), false);
    assert.equal(requiresHeader('playground/a.ts'), false);
    assert.equal(requiresHeader('prototypes/a.ts'), false);
    assert.equal(requiresHeader('src/a.css'), false);
    assert.deepEqual(checkFileText('website/a.astro', 'no header'), []);
    assert.deepEqual(checkFileText('prototypes/a.ts', 'export {};\n'), []);
  });

  it('tells a published crate from an unpublished one', () => {
    assert.equal(publishesCrate('[package]\nname = "a"\npublish = ["crates-io"]\n'), true);
    assert.equal(publishesCrate('[package]\npublish = true\n'), true);
    assert.equal(publishesCrate('[package]\npublish = false\n'), false);
    assert.equal(publishesCrate('[package]\npublish.workspace = true\n'), false);
    assert.equal(publishesCrate('[package]\nname = "a"\n'), false);
  });

  it('needs a published crate to ship LICENSE and NOTICE, its LICENSE equal to the root one', () => {
    const texts = {
      LICENSE: 'Apache License\nVersion 2.0\n',
      'crates/a/Cargo.toml': '[package]\npublish = ["crates-io"]\n',
      'crates/a/LICENSE': 'Apache License\r\nVersion 2.0\r\n',
      'crates/a/NOTICE': 'a\n',
      'crates/b/Cargo.toml': '[package]\npublish.workspace = true\n',
    };
    const read = (repoPath) => texts[repoPath] ?? '';
    assert.deepEqual(checkCrateLicenseFiles(Object.keys(texts), read), []);

    const changed = { ...texts, 'crates/a/LICENSE': 'Apache License\nVersion 2.1\n' };
    assert.match(
      checkCrateLicenseFiles(Object.keys(changed), (p) => changed[p] ?? '')[0],
      /crates\/a\/LICENSE differs from the root LICENSE/u,
    );

    const missing = Object.keys(texts).filter((p) => p !== 'crates/a/NOTICE');
    assert.match(checkCrateLicenseFiles(missing, read)[0], /crates\/a is published to crates\.io but has no NOTICE/u);
  });

  it('lists every problem in a repository', () => {
    const rootDir = mkdtempSync(path.join(tmpdir(), 'rezanova-license-headers-'));
    mkdirSync(path.join(rootDir, 'src'), { recursive: true });
    writeFileSync(path.join(rootDir, 'src/good.ts'), `${TS}\n`);
    writeFileSync(path.join(rootDir, 'src/bad.ts'), 'export {};\n');
    writeFileSync(path.join(rootDir, 'src/style.css'), 'a {}\n');
    assert.deepEqual(validateLicenseHeaders({ rootDir, files: ['src/good.ts', 'src/style.css'] }), {
      checked: 1,
      thirdParty: 0,
    });
    assert.throws(
      () => validateLicenseHeaders({ rootDir, files: ['src/good.ts', 'src/bad.ts'] }),
      /1 problem\(s\)[\s\S]*src\/bad\.ts has no license header/u,
    );
  });
});
