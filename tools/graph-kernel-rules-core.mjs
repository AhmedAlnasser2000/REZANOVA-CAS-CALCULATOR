// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

/**
 * The rules of Graphing's kernel crates (GRAPH-KERNEL1 K1, `docs/architecture/graphing/k1-core-spec.md` G1 and §5).
 * Node built-ins only: the rust-core CI job installs no npm packages.
 *
 * **The float rule.** `rezanova-graph` links the standard library for five float operations only. Each is one
 * instruction natively and in WebAssembly and is exact or correctly rounded by IEEE 754. Every other float method of
 * the standard library is forbidden, and so are the core library's `min`, `max` and `algebraic_*`, whose results the
 * documentation leaves open (either zero of `+0.0` and `-0.0`; any algebraic rewriting). The methods are refused by
 * clippy's `disallowed-methods` in each crate's own `clippy.toml`; this tool checks that those lists are exactly the
 * ones below, that no `std::` path appears in the kernel's sources, and that the lists were derived for the pinned
 * toolchain.
 *
 * **The module rule.** `rezanova-graph` has three modules with the imports of the table below; any other is an error.
 */
export const GRAPH_CRATE = 'rezanova-graph';
/** Crates whose `clippy.toml` carries the float-method list. */
export const FLOAT_RULE_CRATES = ['rezanova-graph', 'rezanova-graph-wasm'];
/** Crates that link the standard library for the allowed float operations only: no `std::` path in their sources. */
export const STD_FLOAT_ONLY_CRATES = ['rezanova-graph'];
/** The float operations taken from the standard library. */
export const FLOAT_METHODS_ALLOWED = ['sqrt', 'floor', 'ceil', 'trunc', 'round_ties_even'];
/**
 * Every other float method that exists only with the standard library on the pinned toolchain (found by compiling
 * `f64::NAME` for every method of the documentation's list with and without the standard library), and the four
 * unstable ones.
 */
export const FLOAT_METHODS_FORBIDDEN = [
  'abs_sub', 'acos', 'acosh', 'asin', 'asinh', 'atan', 'atan2', 'atanh', 'cbrt', 'cos', 'cosh', 'div_euclid', 'exp',
  'exp2', 'exp_m1', 'fract', 'hypot', 'ln', 'ln_1p', 'log', 'log10', 'log2', 'mul_add', 'powf', 'powi', 'rem_euclid',
  'round', 'sin', 'sin_cos', 'sinh', 'tan', 'tanh', 'erf', 'erfc', 'gamma', 'ln_gamma',
];
/** Core-library float methods whose result the documentation leaves open. */
export const FLOAT_METHODS_OPEN = ['min', 'max', 'algebraic_add', 'algebraic_sub', 'algebraic_mul', 'algebraic_div', 'algebraic_rem'];
/** The toolchain the lists were derived for. Raising the pin means deriving them again. */
export const FLOAT_RULE_TOOLCHAIN = '1.100.1';

/** Top-level modules of `rezanova-graph` and what each may import (K1 specification §5). */
export const MODULES = { base: [], kernel: ['base'], exact: ['base'] };

/** Rust source with comments and string literals blanked, so paths in prose are not read as code. */
export function stripRust(text) {
  let out = '';
  let i = 0;
  while (i < text.length) {
    const two = text.slice(i, i + 2);
    if (two === '//') {
      while (i < text.length && text[i] !== '\n') i += 1;
    } else if (two === '/*') {
      let depth = 1;
      i += 2;
      while (i < text.length && depth > 0) {
        if (text.startsWith('/*', i)) { depth += 1; i += 2; } else if (text.startsWith('*/', i)) { depth -= 1; i += 2; } else i += 1;
      }
      out += ' ';
    } else if (text.startsWith(`'"'`, i)) {
      i += 3;
      out += "' '";
    } else if (text[i] === '"') {
      i += 1;
      while (i < text.length && text[i] !== '"') i += text[i] === '\\' ? 2 : 1;
      i += 1;
      out += '""';
    } else {
      out += text[i];
      i += 1;
    }
  }
  return out;
}

function rustFiles(dir, prefix = '') {
  if (!existsSync(dir)) return [];
  const files = [];
  for (const entry of readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
    const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
    if (entry.isDirectory()) files.push(...rustFiles(path.join(dir, entry.name), rel));
    else if (entry.name.endsWith('.rs')) files.push(rel);
  }
  return files;
}

/** The `path = "…"` entries a float-rule crate's `clippy.toml` must hold, sorted. */
export function expectedDisallowedPaths() {
  const methods = [...FLOAT_METHODS_FORBIDDEN, ...FLOAT_METHODS_OPEN];
  return ['f64', 'f32'].flatMap((type) => methods.map((method) => `${type}::${method}`)).sort();
}

/** Errors of the float rule; nothing when the kernel crate does not exist. */
export function checkGraphFloatRule({ rootDir = process.cwd(), cratesDir = 'crates' } = {}) {
  const errors = [];
  const present = FLOAT_RULE_CRATES.filter((name) => existsSync(path.join(rootDir, cratesDir, name, 'Cargo.toml')));
  if (present.length === 0) return errors;

  const toolchainFile = path.join(rootDir, cratesDir, 'rust-toolchain.toml');
  const channel = existsSync(toolchainFile) ? /^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(toolchainFile, 'utf8'))?.[1] : undefined;
  if (channel !== FLOAT_RULE_TOOLCHAIN) {
    errors.push(`the float-method lists of Graphing's kernel were derived for Rust ${FLOAT_RULE_TOOLCHAIN}, and the toolchain is ${channel ?? 'not pinned'}: derive them again from that version's float methods, then set FLOAT_RULE_TOOLCHAIN (tools/graph-kernel-rules-core.mjs)`);
  }

  const expected = expectedDisallowedPaths();
  for (const name of present) {
    const file = `${cratesDir}/${name}/clippy.toml`;
    const full = path.join(rootDir, file);
    if (!existsSync(full)) {
      errors.push(`${file} is missing: it carries the float-method list (K1 specification G1)`);
      continue;
    }
    const found = [...readFileSync(full, 'utf8').matchAll(/^\s*\{\s*path\s*=\s*"([^"]+)"/gmu)].map((m) => m[1]).sort();
    const missing = expected.filter((p) => !found.includes(p));
    const extra = found.filter((p) => !expected.includes(p));
    if (missing.length) errors.push(`${file} does not forbid ${missing.join(', ')}`);
    if (extra.length) errors.push(`${file} lists ${extra.join(', ')}, which the float rule does not hold; change the rule in tools/graph-kernel-rules-core.mjs first`);
    for (const allowed of FLOAT_METHODS_ALLOWED) {
      if (found.includes(`f64::${allowed}`)) errors.push(`${file} forbids f64::${allowed}, one of the five allowed operations`);
    }
  }

  for (const name of STD_FLOAT_ONLY_CRATES.filter((n) => present.includes(n))) {
    const src = path.join(rootDir, cratesDir, name, 'src');
    let externs = 0;
    for (const rel of rustFiles(src)) {
      const file = `${cratesDir}/${name}/src/${rel}`;
      const raw = readFileSync(path.join(src, rel), 'utf8');
      const code = stripRust(raw);
      if (rel === 'lib.rs' && !/^#!\[no_std\]/mu.test(raw)) errors.push(`${file} must declare #![no_std]: the crate keeps the core prelude`);
      for (const m of code.matchAll(/\bextern\s+crate\s+std\b[^;]*;/gu)) {
        externs += 1;
        if (rel !== 'lib.rs' || m[0].replace(/\s+/gu, ' ') !== 'extern crate std;') errors.push(`${file}: the standard library is linked once, as \`extern crate std;\` in lib.rs`);
      }
      const lines = code.split('\n');
      lines.forEach((line, index) => {
        if (/(?<![A-Za-z0-9_])std\s*::/u.test(line) || /\buse\s+std\b/u.test(line)) {
          errors.push(`${file}:${index + 1}: a \`std::\` path; the standard library is linked for five float operations only (K1 specification G1)`);
        }
      });
    }
    if (externs === 0) errors.push(`${cratesDir}/${name}/src/lib.rs must link the standard library with \`extern crate std;\` for the allowed float operations`);
  }
  return errors;
}

/** The module path of a source file: `kernel/round.rs` → ['kernel', 'round']; `kernel/mod.rs` → ['kernel']; `lib.rs` → []. */
export function modulePath(rel) {
  const parts = rel.replace(/\.rs$/u, '').split('/');
  if (parts.at(-1) === 'mod' || (parts.length === 1 && parts[0] === 'lib')) parts.pop();
  return parts;
}

/** The first names of a path that continues at `at`: one name, or the items of a `{…}` group. */
function headNames(code, at) {
  if (code[at] !== '{') {
    const name = /^[A-Za-z_][A-Za-z0-9_]*|^\*/u.exec(code.slice(at))?.[0];
    return name ? [name] : [];
  }
  let depth = 0;
  let item = '';
  const items = [];
  for (let i = at; i < code.length; i += 1) {
    const c = code[i];
    if (c === '{') { depth += 1; if (depth === 1) continue; }
    if (c === '}') { depth -= 1; if (depth === 0) { items.push(item); break; } }
    if (c === ',' && depth === 1) { items.push(item); item = ''; } else item += c;
  }
  return items.map((text) => /^\s*([A-Za-z_][A-Za-z0-9_]*|\*)/u.exec(text)?.[1]).filter(Boolean);
}

/**
 * The top-level names of the crate that `code` (already stripped) reaches, for a file whose module path is `modules`:
 * through `crate::`, through the crate's own name, and through `super::` chains that climb to the crate's root.
 * Inline modules (`mod tests { … }`) are followed, so `use super::*` inside one stays inside its file's module.
 */
export function rootNamesReached(code, modules, crateName = 'rezanova_graph') {
  const names = [];
  const inline = [];
  let depth = 0;
  const re = new RegExp(`\\bmod\\s+[A-Za-z_][A-Za-z0-9_]*\\s*\\{|[{}]|(?<![A-Za-z0-9_])(?:crate|${crateName})\\s*::\\s*|(?<![A-Za-z0-9_:])(?:super\\s*::\\s*)+`, 'gu');
  for (let m = re.exec(code); m; m = re.exec(code)) {
    const text = m[0];
    if (text === '{') depth += 1;
    else if (text === '}') {
      depth -= 1;
      if (inline.length && inline.at(-1) === depth) inline.pop();
    } else if (text.startsWith('mod')) {
      inline.push(depth);
      depth += 1;
    } else if (text.startsWith('super')) {
      const climbs = (text.match(/super/gu) ?? []).length;
      if (climbs >= modules.length + inline.length) names.push(...headNames(code, re.lastIndex));
    } else {
      names.push(...headNames(code, re.lastIndex));
    }
  }
  return names;
}

/** Errors of the module rule; nothing when the kernel crate does not exist. */
export function checkGraphModules({ rootDir = process.cwd(), cratesDir = 'crates' } = {}) {
  const errors = [];
  const src = path.join(rootDir, cratesDir, GRAPH_CRATE, 'src');
  if (!existsSync(src)) return errors;
  for (const rel of rustFiles(src)) {
    const file = `${cratesDir}/${GRAPH_CRATE}/src/${rel}`;
    const modules = modulePath(rel);
    if (modules.length === 0) continue;
    const own = modules[0];
    if (!(own in MODULES)) {
      errors.push(`${file}: the crate's top-level modules are ${Object.keys(MODULES).join(', ')} (K1 specification §5); "${own}" is not one of them`);
      continue;
    }
    const reached = rootNamesReached(stripRust(readFileSync(path.join(src, rel), 'utf8')), modules);
    for (const name of new Set(reached)) {
      if (name === '*') errors.push(`${file}: module ${own} imports everything of the crate's root; name what it imports (K1 specification §5)`);
      else if (name in MODULES && name !== own && !MODULES[own].includes(name)) {
        errors.push(`${file}: module ${own} may not import ${name} (K1 specification §5: ${own} may import ${MODULES[own].join(', ') || 'neither of the others'})`);
      }
    }
  }
  return errors;
}
