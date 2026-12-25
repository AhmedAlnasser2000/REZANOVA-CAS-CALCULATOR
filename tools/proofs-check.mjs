#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Checks the proofs about rezanova-numerics (docs/architecture/numerics/n0-spec.md §4), on Linux x86-64:
//   node tools/proofs-check.mjs            the whole check, from a clean start
//   node tools/proofs-check.mjs --update   writes the translation and proved.txt again; read the difference afterwards
//   node tools/proofs-check.mjs --faults   plants one mistake for each thing the check promises; each must be caught
//                                          (with a word after it: only the faults whose name has that word;
//                                          with 1/2 or 2/2 after it: every second one, for jobs side by side)
// The outside tools (proofs/numerics/tools.json) go into a cache folder outside the repository, about 7 GB:
// REZANOVA_PROOFS_CACHE, or ~/.cache/rezanova-proofs. They only check proofs; nothing of them enters our code or ships.
import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { once } from 'node:events';
import { cpSync, createReadStream, createWriteStream, existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import path from 'node:path';
import { Readable } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import { fileURLToPath } from 'node:url';
import { createGunzip, createZstdDecompress } from 'node:zlib';
import { chooseFaults, compareProved, gapsIn, mathlibImports, hasTwin, parseProved, publicFunctions, storedTranslation, twinName, twinText, unlistedAssumptions, unprovedFunctions } from './proofs-core.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const project = path.join(root, 'proofs/numerics');
const cache = process.env.REZANOVA_PROOFS_CACHE || path.join(homedir(), '.cache/rezanova-proofs');
const work = path.join(cache, 'numerics');
const tools = JSON.parse(readFileSync(path.join(project, 'tools.json'), 'utf8'));
const leanFolder = path.join(cache, tools.lean.folder);
const aeneasFolder = path.join(cache, `aeneas-${tools.aeneas.version}`);

/** bigint's methods, read through the helper crate proofs/numerics/door. */
const THROUGH_THE_DOOR = ['--include=rezanova_bigint::_', '--opaque=rezanova_bigint::nat::mul::mul', '--opaque=rezanova_bigint::nat::mul::square',
  '--opaque=rezanova_bigint::nat::bz::div_rem', '--opaque=rezanova_bigint::nat::newton::div_rem'];
const INTEGERS = ['--start-from=crate::integers', '--start-from=crate::windows'];
/** bigint's functions on digits: the basic product and the basic squaring. */
const ON_DIGITS = ['mul_basecase_into', 'square_basecase_into'].map((f) => `--start-from=crate::nat::mul::${f}`);
/** What is translated: a file of proofs/numerics/Generated/, the crate, the Lean namespace, and Charon's arguments. */
const UNITS = [
  { file: 'Numerics.lean', crate: 'rezanova-numerics', namespace: 'numerics', args: [] },
  { file: 'Integer64.lean', crate: 'door', namespace: 'integer64', args: [...INTEGERS, ...THROUGH_THE_DOOR] },
  { file: 'Integer32.lean', crate: 'door', namespace: 'integer32', args: [...INTEGERS, ...THROUGH_THE_DOOR, '--', '--features', 'limb32'] },
  { file: 'Meters.lean', crate: 'door', namespace: 'meters', args: ['--start-from=crate::meters', ...THROUGH_THE_DOOR] },
  { file: 'Bigint64.lean', crate: 'rezanova-bigint', namespace: 'bigint64', args: ON_DIGITS },
  { file: 'Bigint32.lean', crate: 'rezanova-bigint', namespace: 'bigint32', args: [...ON_DIGITS, '--', '--features', 'limb32'] },
];
/** The lists of what is proved: one for each translation that Lean cannot load beside another. */
const LISTS = ['Proved.lean', 'ProvedBigint.lean', 'ProvedInteger64.lean'];
const OUR_FILES = ['lakefile.toml', 'lean-toolchain', 'lake-manifest.json', ...LISTS, 'Proofs'];

/** The lists in the work folder, with the ones written for 32-bit digits. */
const listsIn = (folder) => readdirSync(folder).filter((f) => /^Proved\w*\.lean$/u.test(f));

/** Runs a program; returns its output, or throws with the end of it. */
function run(command, args, options = {}) {
  const result = spawnSync(command, args, { encoding: 'utf8', maxBuffer: 1 << 28, ...options });
  const output = `${result.stdout ?? ''}${result.stderr ?? ''}`;
  if (result.status !== 0) throw Object.assign(new Error(`${path.basename(command)} ${args.join(' ')} failed`), { output: output || String(result.error ?? '') });
  return output;
}
/** The same without waiting, so that independent programs run side by side. */
async function runBeside(command, args, options = {}) {
  const child = spawn(command, args, { ...options, stdio: ['ignore', 'pipe', 'pipe'] });
  let output = '';
  for (const stream of [child.stdout, child.stderr]) stream.setEncoding('utf8').on('data', (text) => { output += text; });
  const [code] = await once(child, 'close');
  if (code !== 0) throw Object.assign(new Error(`${path.basename(command)} ${args.join(' ')} failed`), { output });
  return output;
}
const lake = (args) => run(path.join(leanFolder, 'bin/lake'), args, { cwd: work, env: { ...process.env, PATH: `${path.join(leanFolder, 'bin')}:${process.env.PATH}` } });

/** Downloads one archive, compares its checksum, and unpacks it into `folder` (a half-unpacked folder never counts). */
async function fetchTool({ url, sha256 }, folder, strip) {
  if (existsSync(folder)) return;
  mkdirSync(cache, { recursive: true });
  const archive = path.join(cache, path.basename(url));
  console.log(`downloading ${url}`);
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
  await pipeline(Readable.fromWeb(response.body), createWriteStream(archive));
  const hash = createHash('sha256');
  await pipeline(createReadStream(archive), hash);
  if (hash.digest('hex') !== sha256) throw new Error(`${url}: the checksum differs from tools.json`);
  const partial = `${folder}.partial`;
  rmSync(partial, { recursive: true, force: true });
  mkdirSync(partial);
  const tar = spawn('tar', ['-x', '-C', partial, `--strip-components=${strip}`], { stdio: ['pipe', 'inherit', 'inherit'] });
  const ended = once(tar, 'close');
  await pipeline(createReadStream(archive), url.endsWith('.zst') ? createZstdDecompress() : createGunzip(), tar.stdin);
  const [code] = await ended;
  if (code !== 0) throw new Error(`${url}: tar ended with ${code}`);
  rmSync(archive);
  renameSync(partial, folder);
}

async function setUp() {
  await fetchTool(tools.lean, leanFolder, 1);
  await fetchTool(tools.aeneas, aeneasFolder, 0);
  const link = path.join(cache, 'aeneas');
  rmSync(link, { force: true });
  symlinkSync(path.basename(aeneasFolder), link);
  if (!run('rustup', ['toolchain', 'list']).includes(tools.rust.toolchain)) {
    run('rustup', ['toolchain', 'install', tools.rust.toolchain, '--profile', 'minimal', ...tools.rust.components.flatMap((c) => ['--component', c])]);
  }
}

/** Downloads the ready-built parts of Mathlib that Aeneas's library and our proofs import, when that list changed. */
function fetchMathlib() {
  const library = path.join(aeneasFolder, 'backends/lean');
  const files = [
    ...readdirSync(path.join(library, 'Aeneas'), { recursive: true }).map((f) => path.join(library, 'Aeneas', f)),
    ...readdirSync(library).map((f) => path.join(library, f)),
    ...readdirSync(path.join(work, 'Proofs')).map((f) => path.join(work, 'Proofs', f)),
    ...listsIn(work).map((f) => path.join(work, f)),
  ].filter((f) => f.endsWith('.lean'));
  const parts = mathlibImports(files.map((f) => readFileSync(f, 'utf8')));
  const wanted = `${readFileSync(path.join(work, 'lake-manifest.json'), 'utf8')}${parts.join('\n')}\n`;
  const note = path.join(work, '.lake/mathlib-parts.txt');
  if (existsSync(note) && readFileSync(note, 'utf8') === wanted) return;
  lake(['exe', 'cache', 'get', ...parts]);
  writeFileSync(note, wanted);
}

/** The helper crate, copied and pointed at the bigint of `crates`. */
function openDoor(crates) {
  const door = path.join(cache, 'door');
  rmSync(door, { recursive: true, force: true });
  cpSync(path.join(project, 'door'), door, { recursive: true, filter: (p) => !['target', 'Cargo.lock'].includes(path.basename(p)) });
  const manifest = path.join(door, 'Cargo.toml');
  writeFileSync(manifest, replaceOnce(readFileSync(manifest, 'utf8'), '../../../crates/', `${crates}/`));
  return door;
}

/** Translates one unit of the crates in `crates`; returns the tool's own text. */
async function translate({ file, crate, namespace, args }, crates, door) {
  const out = path.join(cache, 'translated');
  mkdirSync(out, { recursive: true });
  const name = file.replace('.lean', '').toLowerCase();
  const llbc = path.join(out, `${name}.llbc`);
  const env = { ...process.env, CARGO_TARGET_DIR: path.join(out, `target-${name}`), RUSTFLAGS: '' };
  await runBeside(path.join(aeneasFolder, 'charon'), ['cargo', '--preset=aeneas', `--dest-file=${llbc}`, ...args], { cwd: crate === 'door' ? door : path.join(crates, crate), env });
  await runBeside(path.join(aeneasFolder, 'aeneas'), ['-backend', 'lean', llbc, '-dest', out, '-namespace', namespace, '-no-progress-bar'], { cwd: out });
  return readFileSync(path.join(out, file), 'utf8');
}

/**
 * The check. `crates` is where the Rust is read from, `edit(file, text)` changes a proof file on its way to Lean (the
 * planted faults use both), `retranslate` takes the translation as it comes instead of comparing it with ours, and
 * `assumptions` is the text of ASSUMPTIONS.md. Without `clean`, Lean keeps the results of files that did not change.
 */
async function check({ crates = path.join(root, 'crates'), edit = (_, text) => text, retranslate = false, clean = true, assumptions = readFileSync(path.join(project, 'ASSUMPTIONS.md'), 'utf8') } = {}) {
  const errors = [];
  const door = openDoor(crates);
  const translated = await Promise.all(UNITS.map(async (unit) => ({ ...unit, text: await translate(unit, crates, door) })));
  rmSync(path.join(work, 'Generated'), { recursive: true, force: true });
  rmSync(path.join(work, 'Proofs'), { recursive: true, force: true });
  if (clean) rmSync(path.join(work, '.lake/build'), { recursive: true, force: true });
  mkdirSync(path.join(work, 'Generated'), { recursive: true });
  for (const { file, text } of translated) {
    const stored = path.join(project, 'Generated', file);
    if (!retranslate && (!existsSync(stored) || readFileSync(stored, 'utf8') !== storedTranslation(text))) {
      errors.push(`proofs/numerics/Generated/${file} is not the translation of today's Rust (run --update, then read the difference)`);
    }
    writeFileSync(path.join(work, 'Generated', file), storedTranslation(text));
  }
  for (const entry of OUR_FILES) cpSync(path.join(project, entry), path.join(work, entry), { recursive: true });
  // The proofs for 32-bit digits are written from those for 64-bit digits.
  for (const file of [...LISTS, ...readdirSync(path.join(work, 'Proofs')).map((f) => `Proofs/${f}`)]) {
    const twin = twinName(file);
    const text = readFileSync(path.join(work, file), 'utf8');
    if (twin && (LISTS.includes(file) || hasTwin(text))) writeFileSync(path.join(work, twin), twinText(text));
  }
  for (const file of [...listsIn(work), ...readdirSync(path.join(work, 'Proofs')).map((f) => `Proofs/${f}`)]) {
    const text = edit(file, readFileSync(path.join(work, file), 'utf8'));
    writeFileSync(path.join(work, file), text);
    errors.push(...gapsIn(file, text).map((g) => `a gap in our proofs: ${g}`));
  }
  fetchMathlib();

  let output;
  let refused = false;
  try {
    output = lake(['build']);
  } catch (error) {
    refused = true;
    output = error.output;
    const lines = output.split('\n').filter((l) => /^error: \S+\.lean:\d+/u.test(l));
    errors.push(`Lean refuses a proof: ${lines.slice(0, 3).join(' / ') || output.slice(-600)}`);
  }
  const proved = parseProved(output);
  const lineOf = (file, line) => readFileSync(path.join(crates, file), 'utf8').split('\n')[line - 1];
  const functions = publicFunctions(translated[0].text, { crate: 'rezanova_numerics', namespace: 'numerics', lineOf });
  if (functions.length === 0) errors.push('no public function was found, so the search itself is broken');
  errors.push(...unprovedFunctions(functions, proved).map((f) => `a public function without a proof: ${f}`));
  errors.push(...unlistedAssumptions(proved, assumptions).map((a) => `an assumption that ASSUMPTIONS.md does not name: ${a}`));
  const expected = existsSync(path.join(project, 'proved.txt')) ? readFileSync(path.join(project, 'proved.txt'), 'utf8') : '';
  errors.push(...compareProved(proved, expected));
  return { errors, translated, proved, functions, refused };
}

/** A copy of the crates' sources with one replacement in one file. */
function crateCopy(file, from, to) {
  const copy = path.join(cache, 'faulty-crates');
  rmSync(copy, { recursive: true, force: true });
  cpSync(path.join(root, 'crates'), copy, { recursive: true, filter: (p) => path.basename(p) !== 'target' });
  const full = path.join(copy, file);
  writeFileSync(full, replaceOnce(readFileSync(full, 'utf8'), from, to));
  return copy;
}
function replaceOnce(text, from, to) {
  if (text.split(from).length !== 2) throw new Error(`cannot plant the fault: "${from}" is not there exactly once`);
  return text.replace(from, () => to);
}

const METER = 'rezanova-bigint/src/cost.rs';
const COST = 'rezanova-numerics/src/cost.rs';
const DYADIC = 'rezanova-numerics/src/dyadic.rs';
const ROUND = 'rezanova-numerics/src/round.rs';
const RADIUS = 'rezanova-numerics/src/radius.rs';
const BALL = 'rezanova-numerics/src/ball.rs';
const SUM = 'rezanova-numerics/src/sum.rs';
const LOG = 'rezanova-numerics/src/log2.rs';
const MUL = 'rezanova-bigint/src/nat/mul.rs';
const OPS = 'rezanova-bigint/src/ops.rs';
const ADD = 'rezanova-bigint/src/nat/add.rs';
const LIMB = 'rezanova-bigint/src/limb.rs';
const DIV = 'rezanova-bigint/src/nat/div.rs';
const inProof = (name) => (from, to) => (file, text) => (file === `Proofs/${name}.lean` ? replaceOnce(text, from, to) : text);
const inMeter = inProof('Meter');
/** Each promise of the check, broken on purpose: the options that break it, and what the check must then say. */
const FAULTS = [
  ['the Rust changed, the translation did not', () => ({ crates: crateCopy(METER, 'self.work_left.checked_sub(cost.work)', 'self.work_left.checked_sub(cost.work.saturating_add(1))') }), /is not the translation of today's Rust/u],
  ['a budget refuses its last unit', () => ({ crates: crateCopy(METER, 'self.work_left.checked_sub(cost.work)', 'self.work_left.checked_sub(cost.work.saturating_add(1))'), retranslate: true }), /Lean refuses a proof: error: Proofs\/(?:Bigint)?Meter/u],
  ['a digit equal to 1 is skipped in a product', () => ({ crates: crateCopy(MUL, 'if m == 0 {\n            continue;', 'if m <= 1 {\n            continue;'), retranslate: true }), /Lean refuses a proof: error: Proofs\/Mul/u],
  ['a shift of a negative BigInt rounds the wrong way for one length', () => ({ crates: crateCopy(OPS, 'if neg && nat::shift::low_bits_nonzero(mag.slice(), bits) {', 'if neg && bits != 77 && nat::shift::low_bits_nonzero(mag.slice(), bits) {'), retranslate: true }), /Lean refuses a proof: error: Proofs\/BigInt/u],
  ['a difference loses the borrow into its 100th digit', () => ({ crates: crateCopy(ADD, 'out.push(d);\n        borrow = br;', 'out.push(d);\n        borrow = if i == 98 { 0 } else { br };'), retranslate: true }), /Lean refuses a proof: error: Proofs\/Sub/u],
  // Two equal digits by chance: random tests do not meet it.
  ['three digits by two forget a rare correction', () => ({ crates: crateCopy(LIMB, 'if r1 > d1 || (r1 == d1 && r0 >= d0) {', 'if r1 > d1 {'), retranslate: true }), /Lean refuses a proof: error: Proofs\/Div/u],
  // About one digit in 2^31 needs the correction with 32-bit digits: only made cases meet it.
  ['the long division forgets to add the divisor back', () => ({ crates: crateCopy(DIV, 'add_back(w, d);\n    qhat.wrapping_sub(1)', 'qhat.wrapping_sub(1)'), retranslate: true }), /Lean refuses a proof: error: Proofs\/Knuth/u],
  // No test can see this one: the answers and the charges stay the same.
  ['the work comes before the charge', () => ({ crates: crateCopy(DYADIC, 'budget.charge(self.add_cost(other)?)?;\n        Ok(self.combine(other, false))', 'let cost = self.add_cost(other)?;\n        let sum = self.combine(other, false);\n        budget.charge(cost)?;\n        Ok(sum)'), retranslate: true }), /Lean refuses a proof: error: Proofs\/Sum/u],
  ['a tie is not rounded to even', () => ({ crates: crateCopy(ROUND, 'Some(1) => &half - &BigInt::ONE,', 'Some(1) => up,'), retranslate: true }), /Lean refuses a proof: error: Proofs\/Round\.lean/u],
  // One divisor in 2^29: random tests do not meet it.
  ['a radius forgets the remainder for one divisor', () => ({ crates: crateCopy(RADIUS, 'if quotient * den == num {', 'if quotient * den == num || den == 987_654_321 {'), retranslate: true }), /Lean refuses a proof: error: Proofs\/Radius\.lean/u],
  ['a quotient of balls checks its range once less', () => ({ crates: crateCopy(BALL, '        if !in_range(part - least) {\n            return false;\n        }\n', ''), retranslate: true }), /Lean refuses a proof: error: Proofs\/BallDiv\.lean/u],
  // The mistake the proofs found on 2026-12-25: a release build answered instead of refusing.
  ['a sum of two exponents leaves 64 bits', () => ({ crates: crateCopy(SUM, 'a.saturating_add(b)', 'a.wrapping_add(b)'), retranslate: true }), /Lean refuses a proof: error: Proofs\/SumSizes\.lean/u],
  ['a long sum stops counting its cuts', () => ({ crates: crateCopy(SUM, 'if self.lose(x.middle(), y.middle(), plan.low) {', 'if self.lose(x.middle(), y.middle(), plan.low) && self.cut < 100_000 {'), retranslate: true }), /Lean refuses a proof: error: Proofs\/SumFill\.lean/u],
  ['a long sum chooses a window that is one bit too short', () => ({ crates: crateCopy(SUM, 'if plan.bits <= 512 {', 'if plan.bits <= 513 {'), retranslate: true }), /Lean refuses a proof: error: Proofs\/SumFill\.lean/u],
  ['one step of a logarithm rounds to the wrong side', () => ({ crates: crateCopy(LOG, '2 * (z.exponent() - shift), precision, way)', '2 * (z.exponent() - shift), precision, if i == 900 { Way::Down } else { way })'), retranslate: true }), /Lean refuses a proof: error: Proofs\/Log\.lean/u],
  ['two assumed facts contradict each other', () => ({ edit: inProof('Bigint')('fine x → bits (val x) + k.val ≤ 2^30 →', 'fine x →') }), /Lean refuses a proof: .*Proofs\/Model/u],
  ['a theorem gets one more condition', () => ({ edit: inProof('Dyadic')('theorem refusal_from (s : rezanova_bigint.cost.Stop) :', 'theorem refusal_from (s : rezanova_bigint.cost.Stop) (_more : s = s) :') }), /not in proved\.txt: \S+ \| Dyadics\.refusal_from \| [^|]+ \| Eq/u],
  ['a proof has a gap', () => ({ edit: inMeter('  unfold cost.plus\n', '  sorry\n') }), /a gap in our proofs: Proofs\/Meter\.lean/u],
  ['a proof uses one more assumption', () => ({ edit: inMeter('  unfold cost.plus\n', '  have _more := @rezanova_bigint.repr.BigInt.bit_len\n  unfold cost.plus\n') }), /not in proved\.txt: numerics\.cost\.plus .*bit_len/u],
  ['an assumption is not written in ASSUMPTIONS.md', () => ({ assumptions: '' }), /an assumption that ASSUMPTIONS\.md does not name: \S*bit_len/u],
  ['a new public function has no proof', () => ({ crates: crateCopy(COST, '/// The size of an integer', '/// Twice a size.\npub fn twice(size: u64) -> u64 {\n    size.saturating_add(size)\n}\n\n/// The size of an integer'), retranslate: true }), /a public function without a proof: numerics\.cost\.twice/u],
];

const mode = process.argv[2] ?? '';
if (!['', '--update', '--faults'].includes(mode)) throw new Error(`unknown option ${mode} (use --update or --faults)`);
const started = Date.now();
await setUp();
if (mode === '--faults') {
  let missed = 0;
  const chosen = chooseFaults(FAULTS, process.argv[3] ?? '');
  for (const [name, plant, expected] of chosen) {
    const { errors } = await check({ ...plant(), clean: false });
    const caught = errors.find((e) => expected.test(e));
    if (!caught) missed += 1;
    console.log(`${caught ? 'caught' : 'MISSED'}: ${name}${caught ? '' : `\n  the check said: ${errors.join('\n  ') || 'nothing'}`}`);
  }
  if (missed > 0) process.exitCode = 1;
} else {
  const { errors, translated, proved, functions, refused } = await check({ retranslate: mode === '--update' });
  if (mode === '--update') {
    mkdirSync(path.join(project, 'Generated'), { recursive: true });
    for (const { file, text } of translated) writeFileSync(path.join(project, 'Generated', file), storedTranslation(text));
    // When Lean refuses something, its list is not complete: the old one stays.
    if (!refused) writeFileSync(path.join(project, 'proved.txt'), `${proved.join('\n')}\n`);
    console.log(`wrote proofs/numerics/Generated${refused ? '' : ' and proofs/numerics/proved.txt'}`);
  }
  const left = mode === '--update' ? errors.filter((e) => !e.includes('proved.txt')) : errors;
  if (left.length > 0) {
    console.error(`proof check FAILED:\n  ${left.join('\n  ')}`);
    process.exitCode = 1;
  } else {
    console.log(`proof check passed in ${Math.round((Date.now() - started) / 1000)} s: ${proved.length} theorems, all ${functions.length} public functions of rezanova-numerics among them.`);
  }
}
