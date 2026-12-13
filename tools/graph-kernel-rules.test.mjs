// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import test from 'node:test';
import {
  FLOAT_METHODS_ALLOWED, FLOAT_METHODS_FORBIDDEN, FLOAT_METHODS_OPEN, FLOAT_RULE_TOOLCHAIN, checkGraphFloatRule,
  checkGraphModules, expectedDisallowedPaths, modulePath, rootNamesReached, stripRust,
} from './graph-kernel-rules-core.mjs';

function fixture(files) {
  const rootDir = mkdtempSync(path.join(tmpdir(), 'graph-kernel-rules-'));
  for (const [file, text] of Object.entries(files)) {
    const full = path.join(rootDir, file);
    mkdirSync(path.dirname(full), { recursive: true });
    writeFileSync(full, text);
  }
  return rootDir;
}

const CLIPPY = `disallowed-methods = [\n${expectedDisallowedPaths().map((p) => `    { path = "${p}", reason = "r" },`).join('\n')}\n]\n`;
const LIB = '//! Docs may say `std::` and `crate::exact` freely.\n#![no_std]\n#![forbid(unsafe_code)]\nextern crate alloc;\nextern crate std;\npub mod base;\npub mod exact;\npub mod kernel;\n';
const GOOD = {
  'crates/rust-toolchain.toml': `[toolchain]\nchannel = "${FLOAT_RULE_TOOLCHAIN}"\n`,
  'crates/rezanova-graph/Cargo.toml': '[package]\nname = "rezanova-graph"\n',
  'crates/rezanova-graph/clippy.toml': CLIPPY,
  'crates/rezanova-graph/src/lib.rs': LIB,
  'crates/rezanova-graph/src/base/mod.rs': '//! base\npub mod rational;\n',
  'crates/rezanova-graph/src/base/rational.rs': 'use alloc::vec::Vec;\nuse super::Thing;\npub fn f(x: f64) -> f64 { x.sqrt() }\n',
  'crates/rezanova-graph/src/kernel/mod.rs': '//! kernel\nuse crate::base::rational::f;\n#[cfg(test)]\nmod tests {\n    use super::*;\n}\n',
  'crates/rezanova-graph/src/kernel/round.rs': 'use crate::{base::rational, kernel::Other};\nuse super::super::base::rational::f;\n',
  'crates/rezanova-graph/src/exact/mod.rs': '//! exact: it may not import the kernel, as in `crate::kernel`.\nuse crate::base::rational::f;\n',
  'crates/rezanova-graph-wasm/Cargo.toml': '[package]\nname = "rezanova-graph-wasm"\n',
  'crates/rezanova-graph-wasm/clippy.toml': CLIPPY,
  'crates/rezanova-graph-wasm/src/lib.rs': 'use std::cell::RefCell;\n',
};
const withFile = (file, text) => fixture({ ...GOOD, [file]: text });

test('the lists: five allowed, and no method is both allowed and forbidden', () => {
  assert.deepEqual(FLOAT_METHODS_ALLOWED, ['sqrt', 'floor', 'ceil', 'trunc', 'round_ties_even']);
  const forbidden = [...FLOAT_METHODS_FORBIDDEN, ...FLOAT_METHODS_OPEN];
  assert.equal(new Set(forbidden).size, forbidden.length);
  for (const allowed of FLOAT_METHODS_ALLOWED) assert.ok(!forbidden.includes(allowed));
  for (const must of ['sin', 'mul_add', 'powf', 'powi', 'round', 'min', 'max']) assert.ok(forbidden.includes(must), must);
  assert.equal(expectedDisallowedPaths().length, 2 * forbidden.length);
});

test('accepts the kernel crates as specified; the boundary crate may use the standard library', () => {
  const rootDir = fixture(GOOD);
  assert.deepEqual(checkGraphFloatRule({ rootDir }), []);
  assert.deepEqual(checkGraphModules({ rootDir }), []);
});

test('does nothing where the kernel crates do not exist', () => {
  const rootDir = fixture({ 'crates/rust-toolchain.toml': '[toolchain]\nchannel = "1.0.0"\n' });
  assert.deepEqual(checkGraphFloatRule({ rootDir }), []);
  assert.deepEqual(checkGraphModules({ rootDir }), []);
});

test('float rule: a std:: path in the kernel is refused, in a use and inline, and not in prose or strings', () => {
  for (const text of ['use std::collections::HashMap;\n', 'pub fn f() { let _ = ::std::f64::consts::PI; }\n', 'use std as s;\n', 'fn f() { std :: mem::drop(1); }\n']) {
    const errors = checkGraphFloatRule({ rootDir: withFile('crates/rezanova-graph/src/kernel/round.rs', text) });
    assert.ok(errors.some((e) => e.includes('kernel/round.rs:1') && e.includes('`std::` path')), text);
  }
  for (const text of ['// std::mem is not used\n/* nor std::fs */\npub const S: &str = "std::x";\nfn my_std() {}\nuse core::f64;\n']) {
    assert.deepEqual(checkGraphFloatRule({ rootDir: withFile('crates/rezanova-graph/src/kernel/round.rs', text) }), []);
  }
});

test('float rule: the standard library is linked once, plainly, in lib.rs of a no_std crate', () => {
  const renamed = checkGraphFloatRule({ rootDir: withFile('crates/rezanova-graph/src/lib.rs', LIB.replace('extern crate std;', 'extern crate std as s;')) });
  assert.ok(renamed.some((e) => e.includes('linked once')));
  const second = checkGraphFloatRule({ rootDir: withFile('crates/rezanova-graph/src/kernel/mod.rs', 'extern crate std;\n') });
  assert.ok(second.some((e) => e.includes('kernel/mod.rs') && e.includes('linked once')));
  const none = checkGraphFloatRule({ rootDir: withFile('crates/rezanova-graph/src/lib.rs', LIB.replace('extern crate std;\n', '')) });
  assert.ok(none.some((e) => e.includes('must link the standard library')));
  const withStd = checkGraphFloatRule({ rootDir: withFile('crates/rezanova-graph/src/lib.rs', LIB.replace('#![no_std]\n', '')) });
  assert.ok(withStd.some((e) => e.includes('#![no_std]')));
});

test('float rule: each clippy.toml holds exactly the lists', () => {
  for (const crate of ['rezanova-graph', 'rezanova-graph-wasm']) {
    const file = `crates/${crate}/clippy.toml`;
    const weaker = checkGraphFloatRule({ rootDir: withFile(file, CLIPPY.replace('    { path = "f64::sin", reason = "r" },\n', '')) });
    assert.ok(weaker.some((e) => e.includes(file) && e.includes('does not forbid f64::sin')), crate);
    const mulAdd = checkGraphFloatRule({ rootDir: withFile(file, CLIPPY.replace('    { path = "f64::mul_add", reason = "r" },\n', '')) });
    assert.ok(mulAdd.some((e) => e.includes('does not forbid f64::mul_add')), crate);
    const stricter = checkGraphFloatRule({ rootDir: withFile(file, CLIPPY.replace(']\n', '    { path = "f64::sqrt", reason = "r" },\n]\n')) });
    assert.ok(stricter.some((e) => e.includes('forbids f64::sqrt')), crate);
    const { [file]: _dropped, ...rest } = GOOD;
    assert.ok(checkGraphFloatRule({ rootDir: fixture(rest) }).some((e) => e.includes(`${file} is missing`)), crate);
  }
});

test('float rule: a raised toolchain asks for the lists to be derived again', () => {
  const errors = checkGraphFloatRule({ rootDir: withFile('crates/rust-toolchain.toml', '[toolchain]\nchannel = "1.101.0"\n') });
  assert.ok(errors.some((e) => e.includes('derive them again') && e.includes('1.101.0')));
});

test('module rule: base imports neither, kernel and exact import base only', () => {
  const cases = [
    ['base/rational.rs', 'use crate::kernel::Interval;\n', 'module base may not import kernel'],
    ['base/mod.rs', 'use crate::exact::Thing;\n', 'module base may not import exact'],
    ['kernel/round.rs', 'use crate::exact::Thing;\n', 'module kernel may not import exact'],
    ['exact/mod.rs', 'use crate::kernel::Interval;\n', 'module exact may not import kernel'],
    ['kernel/round.rs', 'use crate::{base::rational, exact::Thing};\n', 'module kernel may not import exact'],
    ['kernel/round.rs', 'use crate::{base::{a, b}, exact};\n', 'module kernel may not import exact'],
    ['kernel/round.rs', 'use super::super::exact::Thing;\n', 'module kernel may not import exact'],
    ['kernel/mod.rs', 'use super::exact::Thing;\n', 'module kernel may not import exact'],
    ['kernel/round.rs', 'fn f() { let _ = crate::exact::thing(); }\n', 'module kernel may not import exact'],
    ['kernel/round.rs', 'fn f() { let _ = rezanova_graph::exact::thing(); }\n', 'module kernel may not import exact'],
    ['kernel/mod.rs', 'mod inner {\n    use super::super::exact::Thing;\n}\n', 'module kernel may not import exact'],
    ['kernel/round.rs', 'use crate::*;\n', 'imports everything'],
    ['kernel/mod.rs', 'use super::*;\n', 'imports everything'],
  ];
  for (const [rel, text, message] of cases) {
    const errors = checkGraphModules({ rootDir: withFile(`crates/rezanova-graph/src/${rel}`, text) });
    assert.ok(errors.some((e) => e.includes(rel) && e.includes(message)), `${rel}: ${text}`);
  }
});

test('module rule: paths that stay inside a module, prose and visibility are not imports', () => {
  const fine = [
    ['kernel/round.rs', 'use super::interval::Interval;\nuse crate::kernel::interval;\npub(crate) fn f() {}\n'],
    ['kernel/mod.rs', '// crate::exact is not imported\n#[cfg(test)]\nmod tests {\n    use super::*;\n    mod deeper {\n        use super::super::*;\n    }\n}\nfn after() { let _ = super_duper::exact(); }\n'],
    ['base/deep/more.rs', 'use super::super::rational::f;\n'],
  ];
  for (const [rel, text] of fine) {
    const { ['crates/rezanova-graph/src/base/mod.rs']: _b, ...rest } = GOOD;
    const rootDir = fixture({ ...rest, 'crates/rezanova-graph/src/base/mod.rs': '//! base\n', [`crates/rezanova-graph/src/${rel}`]: text });
    assert.deepEqual(checkGraphModules({ rootDir }), [], rel);
  }
});

test('module rule: a fourth top-level module is refused', () => {
  const errors = checkGraphModules({ rootDir: withFile('crates/rezanova-graph/src/extra.rs', 'pub fn f() {}\n') });
  assert.ok(errors.some((e) => e.includes('extra.rs') && e.includes('top-level modules are base, kernel, exact')));
});

test('helpers: module paths, reached names, stripped source', () => {
  assert.deepEqual(modulePath('lib.rs'), []);
  assert.deepEqual(modulePath('kernel/mod.rs'), ['kernel']);
  assert.deepEqual(modulePath('kernel/round.rs'), ['kernel', 'round']);
  assert.deepEqual(rootNamesReached('use crate::{base::x, self, exact};', ['kernel']), ['base', 'self', 'exact']);
  assert.deepEqual(rootNamesReached('use super::a; use super::super::b;', ['kernel', 'round']), ['b']);
  assert.equal(stripRust('a // std::x\nb /* c /* d */ e */ f "g\\"h" \'"\' i').replace(/\s+/gu, ' '), 'a b f "" \' \' i');
});

test('the repository satisfies both rules, and its clippy lists are the same file', () => {
  assert.deepEqual(checkGraphFloatRule(), []);
  assert.deepEqual(checkGraphModules(), []);
  assert.equal(readFileSync('crates/rezanova-graph/clippy.toml', 'utf8'), readFileSync('crates/rezanova-graph-wasm/clippy.toml', 'utf8'));
});
