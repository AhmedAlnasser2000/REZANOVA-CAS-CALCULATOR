// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The text side of the proof check (tools/proofs-check.mjs; docs/architecture/numerics/n0-spec.md §4). It runs nothing.

const SOURCE_LINE = /\n[ \t]*Source: '[^']+', lines \d+:\d+-\d+:\d+(?:; this code is generated from a macro invocation at: '[^']+', lines \d+:\d+-\d+:\d+)?(?=\s)/gu;

/** The translation as we keep it: without the Rust line numbers, so moving code does not change it. */
export const storedTranslation = (text) => text.replace(SOURCE_LINE, '');

/**
 * The crate's public functions in the tool's output, by their Lean names. Code that `#[derive(…)]` wrote is left out:
 * `lineOf(file, line)` gives the Rust line a function comes from, and derived code comes from the `derive` line.
 */
export function publicFunctions(text, { crate, namespace, lineOf }) {
  const found = [];
  // A function's comment ends its name with a colon; a type's or a constant's does not.
  const comment = new RegExp(String.raw`/-- \[${crate}::[^\]]*(?:\[[^\]]*\][^\]]*)*\]:\n[ \t]*Source: '([^']+)', lines (\d+):[^\n]*\n[ \t]*Visibility: public -/\n(?:@\[[^\n]*\]\n)*def (\S+)`, 'gu');
  for (const [, file, line, name] of text.matchAll(comment)) {
    if (!/#\[derive\(/u.test(lineOf(file, Number(line)) ?? '')) found.push(`${namespace}.${name}`);
  }
  return found;
}

/** The parts of Mathlib that these Lean files import: only they, and what they import, are downloaded. */
export const mathlibImports = (texts) =>
  [...new Set(texts.flatMap((t) => [...t.matchAll(/^(?:public )?(?:meta )?import (?:all )?(Mathlib(?:\.[\w']+)*)/gmu)].map((m) => m[1])))].sort();

const DIGIT_SIZE = /-- <digit size>\n.*?-- <\/digit size>\n/gsu;

/** Whether a proof file for 64-bit digits marks what depends on the digit size, so that its 32-bit twin can be written. */
export const hasTwin = (text) => text.search(DIGIT_SIZE) >= 0;

/** The name of the 32-bit twin of a file for 64-bit digits, or nothing. */
export const twinName = (file) => (/64\.lean$/u.test(file) ? file.replace(/64\.lean$/u, '32.lean') : undefined);

/** A proof file for 32-bit digits, from the one for 64-bit digits: other names everywhere, other digits between the marks. */
export const twinText = (text) =>
  text
    .replace(/\b(Integer|Nat|Shift|Sub|Signed|Div|DivParts|DivSmall|DivWhole|Quotient|Knuth|Fixed|FixedMul|Load|Known|BigInt|Bigint|Square|Mul|Words|integer|bigint)64\b/gu, '$132')
    .replace(/with 64-bit(\s)digits/gu, 'with 32-bit$1digits')
    .replace(DIGIT_SIZE, (part) =>
      part
        .replace(/(?<=#)u64\b/gu, 'u32')
        .replace(/\b(Clone|PartialEq|)U64\b/gu, '$1U32')
        .replace(/FromU64Bool/gu, 'FromU32Bool')
        .replace(/=> 64\b/gu, '=> 32')
        // A double digit.
        .replace(/\bU128\b/gu, 'U64')
        .replace(/FromU128U64/gu, 'FromU64U32'),
    );

/** The lines `function | theorem | assumptions | conditions` that the lists `Proved*.lean` printed, in the lists' order. */
export const parseProved = (output) =>
  [...output.matchAll(/(?:info: )?(Proved\w*\.lean):(\d+):\d+:(?: info:)? (\S+ \| \S+ \| [^\n]+)/gu)]
    .sort(([, a, m], [, b, n]) => a.localeCompare(b) || m - n)
    .map(([, , , line]) => line.trim());

/** What differs between the lines printed now and the expected file. */
export function compareProved(lines, expectedText) {
  const expected = expectedText.split('\n').filter(Boolean);
  return [
    ...lines.filter((l) => !expected.includes(l)).map((l) => `not in proved.txt: ${l}`),
    ...expected.filter((l) => !lines.includes(l)).map((l) => `in proved.txt, but not proved now: ${l}`),
  ];
}

/** The public functions no theorem in `lines` is about. */
export function unprovedFunctions(functions, lines) {
  const proved = new Set(lines.map((l) => l.split(' | ')[0]));
  return functions.filter((f) => !proved.has(f));
}

/** Lean's own three axioms, which nearly every proof rests on; or `nothing`. */
const STANDARD = new Set(['Classical.choice', 'Quot.sound', 'propext', 'nothing']);

/** Assumptions in `lines` that are neither Lean's own nor named, in backquotes, in ASSUMPTIONS.md. */
export const unlistedAssumptions = (lines, assumptionsText) =>
  lines.flatMap((l) => {
    const [, theorem, names] = l.split(' | ');
    return names.split(', ').filter((n) => !STANDARD.has(n) && !assumptionsText.includes(`\`${n}\``)).map((n) => `${n} (used by ${theorem})`);
  });

const GAPS = [
  /(?<![\w.])(?:sorry|admit|native_decide)(?![\w'])/u,
  // `#print axioms` is a question, not an assumption.
  /(?<![\w.#])(?:axiom|unsafe)(?![\w'])/u,
  /@\[[^\]]*\b(?:implemented_by|extern|csimp)\b/u,
  /\bdebug\.\w+/u,
];

/** Gaps in our own proof files, and ways around Lean's checker. Comments are not read. */
export function gapsIn(file, text) {
  const code = text.replace(/\/-[\s\S]*?-\//gu, (c) => c.replace(/[^\n]/gu, ' ')).replace(/--[^\n]*/gu, '');
  return code.split('\n').flatMap((line, i) => (GAPS.some((g) => g.test(line)) ? [`${file}:${i + 1}: ${line.trim()}`] : []));
}

/** The planted mistakes to run: all, those whose name has a word, or part k of n ("1/2": the first, the third, and so on). */
export function chooseFaults(faults, choice) {
  const part = /^(\d+)\/(\d+)$/u.exec(choice);
  if (part && (Number(part[1]) < 1 || Number(part[1]) > Number(part[2]))) throw new Error(`there is no part ${choice}`);
  const chosen = part
    ? faults.filter((_, i) => i % Number(part[2]) === Number(part[1]) - 1)
    : faults.filter(([name]) => name.includes(choice));
  if (chosen.length === 0) throw new Error(`no fault has "${choice}" in its name`);
  return chosen;
}
