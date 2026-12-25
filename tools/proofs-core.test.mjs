// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import test from 'node:test';
import { chooseFaults, compareProved, gapsIn, hasTwin, mathlibImports, parseProved, publicFunctions, storedTranslation, twinName, twinText, unlistedAssumptions, unprovedFunctions } from './proofs-core.mjs';

const TRANSLATION = `/-- [rezanova_numerics::cost::words_of_bits]:
    Source: 'rezanova-numerics/src/cost.rs', lines 2:0-4:1
    Visibility: public -/
def cost.words_of_bits (bits : Std.U64) : Result Std.U64 := do
  ok bits

/-- [rezanova_numerics::cost::helper]:
    Source: 'rezanova-numerics/src/cost.rs', lines 5:0-5:9 -/
def cost.helper (bits : Std.U64) : Result Std.U64 := do
  ok bits

/-- [rezanova_numerics::meter::Stop]
    Source: 'rezanova-numerics/src/meter.rs', lines 2:0-2:9
    Visibility: public -/
inductive meter.Stop where

/-- [rezanova_numerics::meter::{impl core::clone::Clone for rezanova_numerics::meter::Stop}::clone]:
    Source: 'rezanova-numerics/src/meter.rs', lines 1:9-1:14
    Visibility: public -/
def meter.Stop.Insts.CoreCloneClone.clone
  (self : meter.Stop) : Result meter.Stop := do
  ok self

/-- [rezanova_numerics::meter::{impl core::clone::Clone for rezanova_numerics::meter::Own}::clone]:
    Source: 'rezanova-numerics/src/meter.rs', lines 4:4-6:5
    Visibility: public -/
def meter.Own.Insts.CoreCloneClone.clone
  (self : meter.Own) : Result meter.Own := do
  ok self

/-- [rezanova_bigint::repr::{rezanova_bigint::repr::BigInt}::bit_len]:
    Source: 'rezanova-bigint/src/repr.rs', lines 174:4-174:32
    Visibility: public -/
axiom rezanova_bigint.repr.BigInt.bit_len
  : rezanova_bigint.repr.BigInt → Result Std.U64
`;
const RUST = {
  'rezanova-numerics/src/cost.rs': '\npub fn words_of_bits() {}\n',
  'rezanova-numerics/src/meter.rs': '#[derive(Clone, Copy)]\npub enum Stop {}\nimpl Clone for Own {\n    fn clone(&self) -> Own {\n',
};
const lineOf = (file, line) => RUST[file].split('\n')[line - 1];

test('the stored translation leaves out line numbers, so moving code does not change it', () => {
  const moved = TRANSLATION.replace('lines 2:0-4:1', 'lines 12:0-14:1');
  assert.notEqual(moved, TRANSLATION);
  assert.equal(storedTranslation(moved), storedTranslation(TRANSLATION));
  assert.ok(!storedTranslation(TRANSLATION).includes('Source:'));
  assert.ok(storedTranslation(TRANSLATION).includes('Visibility: public -/'));
  assert.ok(storedTranslation(TRANSLATION).includes('/-- [rezanova_numerics::cost::helper]: -/'));
  assert.notEqual(storedTranslation(TRANSLATION.replace('ok bits', 'ok 0#u64')), storedTranslation(TRANSLATION));
});

test('drops the line numbers of code that a macro wrote, too', () => {
  const at = (a, b) => `/-- [rezanova_bigint::ops::add]:\n    Source: 'rezanova-bigint/src/ops.rs', lines ${a}:12-${a}:52; this code is generated from a macro invocation at: 'rezanova-bigint/src/ops.rs', lines ${b}:0-${b}:29\n    Visibility: public -/\naxiom add\n`;
  assert.equal(storedTranslation(at(146, 171)), '/-- [rezanova_bigint::ops::add]:\n    Visibility: public -/\naxiom add\n');
  assert.equal(storedTranslation(at(156, 181)), storedTranslation(at(146, 171)));
});

test('finds the public functions of the crate: hand-written trait code counts, derived code does not', () => {
  assert.deepEqual(publicFunctions(TRANSLATION, { crate: 'rezanova_numerics', namespace: 'numerics', lineOf }), [
    'numerics.cost.words_of_bits',
    'numerics.meter.Own.Insts.CoreCloneClone.clone',
  ]);
});

const OUTPUT = `info: Proved.lean:27:0: a.f | T.f_spec | Quot.sound, propext
✔ [1/2] Built something
Proved.lean:28:0: info: a.g | T.g_spec | Classical.choice, Quot.sound, propext
`;

test('reads what Lean printed and names every difference from the expected list', () => {
  const lines = parseProved(OUTPUT);
  assert.deepEqual(lines, ['a.f | T.f_spec | Quot.sound, propext', 'a.g | T.g_spec | Classical.choice, Quot.sound, propext']);
  assert.deepEqual(compareProved(lines, `${lines.join('\n')}\n`), []);
  assert.deepEqual(compareProved(lines, 'a.f | T.f_spec | propext\n'), [
    'not in proved.txt: a.f | T.f_spec | Quot.sound, propext',
    'not in proved.txt: a.g | T.g_spec | Classical.choice, Quot.sound, propext',
    'in proved.txt, but not proved now: a.f | T.f_spec | propext',
  ]);
});

test('reads several lists, in their own order, whichever Lean finished first', () => {
  const output = 'info: ProvedBigint.lean:9:0: b.f | T.b | propext | always\ninfo: Proved.lean:12:0: a.g | T.g | propext | always\ninfo: Proved.lean:7:0: a.f | T.f | propext | always\n';
  assert.deepEqual(parseProved(output).map((l) => l.split(' ')[0]), ['a.f', 'a.g', 'b.f']);
});

test('writes the proof for 32-bit digits: names everywhere, digits only between the marks', () => {
  const text = 'import Proofs.Nat64\n-- <digit size>\nabbrev Digit := U64\nlocal notation "BITS" => 64\nlocal notation "ZERO" => 0#u64\ntheorem to_u64 (x : Word) : CloneU64 x\nabbrev Wide := U128\ntheorem w : FromU128U64 x\n-- </digit size>\ntheorem f (k : U64) : integer64.f k = 0#u64\n';
  assert.equal(hasTwin(text), true);
  assert.equal(hasTwin('theorem f (k : U64) : k = k\n'), false);
  assert.equal(twinName('Proofs/Nat64.lean'), 'Proofs/Nat32.lean');
  assert.equal(twinName('Proofs/Digits.lean'), undefined);
  assert.equal(
    twinText(text),
    'import Proofs.Nat32\n-- <digit size>\nabbrev Digit := U32\nlocal notation "BITS" => 32\nlocal notation "ZERO" => 0#u32\ntheorem to_u64 (x : Word) : CloneU32 x\nabbrev Wide := U64\ntheorem w : FromU64U32 x\n-- </digit size>\ntheorem f (k : U64) : integer32.f k = 0#u64\n',
  );
});

test('names a public function without a proof', () => {
  const lines = parseProved(OUTPUT);
  assert.deepEqual(unprovedFunctions(['a.f', 'a.g'], lines), []);
  assert.deepEqual(unprovedFunctions(['a.f', 'a.h'], lines), ['a.h']);
});

test('finds the parts of Mathlib that files import, in every form of the import line', () => {
  const a = 'module\npublic import Mathlib.Data.Nat.Basic\nimport Aeneas\nimport Mathlib.Tactic\n';
  const b = 'public meta import Mathlib.Order.Basic\nimport all Mathlib.Tactic\n-- import Mathlib.Not.This\n';
  assert.deepEqual(mathlibImports([a, b]), ['Mathlib.Data.Nat.Basic', 'Mathlib.Order.Basic', 'Mathlib.Tactic']);
});

test('names an assumption that is neither standard in Lean nor written in ASSUMPTIONS.md', () => {
  const lines = ['a.f | T.f_spec | Classical.choice, Quot.sound, propext', 'a.g | T.g_spec | n.BigInt.bit_len, propext'];
  assert.deepEqual(unlistedAssumptions(lines, 'A1 `n.BigInt.bit_len` is exact.'), []);
  assert.deepEqual(unlistedAssumptions(lines, 'A1 `n.BigInt` is exact.'), ['n.BigInt.bit_len (used by T.g_spec)']);
  assert.deepEqual(unlistedAssumptions(['a.f | T.f_spec | Lean.ofReduceBool'], ''), ['Lean.ofReduceBool (used by T.f_spec)']);
  // The fourth part, the theorem's conditions, is not an assumption; and a proof may rest on nothing.
  assert.deepEqual(unlistedAssumptions(['a.f | T.f_spec | A.Facts, propext | A.Good, Eq', 'a.g | T.g_spec | nothing | always'], ''), ['A.Facts (used by T.f_spec)']);
});

test('finds gaps and ways around the checker, but not the words inside a comment or a longer name', () => {
  for (const text of ['  sorry', 'axiom cheat : False', '@[simp] axiom', 'by native_decide', '@[implemented_by f]', 'unsafe def x', '  admit', '@[extern "f"]', 'set_option debug.skipKernelTC true']) {
    assert.equal(gapsIn('A.lean', `theorem a : True := by\n${text}\n`).length, 1, text);
  }
  assert.deepEqual(gapsIn('A.lean', '-- no sorry here\n/- nor an axiom\n   sorry -/\ntheorem sorry_free : True := trivial\n#print axioms sorry_free\n'), []);
});

test('the parts of the planted mistakes cover each one exactly once', () => {
  const faults = ['a', 'b', 'c', 'd', 'e'].map((name) => [`fault ${name}`]);
  assert.deepEqual(chooseFaults(faults, ''), faults);
  assert.deepEqual(chooseFaults(faults, 'ult c'), [faults[2]]);
  assert.deepEqual(chooseFaults(faults, '1/2'), [faults[0], faults[2], faults[4]]);
  assert.deepEqual([...chooseFaults(faults, '1/2'), ...chooseFaults(faults, '2/2')].sort(), faults);
  assert.throws(() => chooseFaults(faults, 'x'), /no fault has "x"/u);
  for (const part of ['0/2', '3/2']) assert.throws(() => chooseFaults(faults, part), /there is no part/u);
});
