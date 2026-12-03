// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Our MathLive extension package (W0A-5 MATHLIVE1; math input language spec §10). It is built on MathLive's public
// API only, and MathLive's source is never edited. If an internal is ever needed, it goes in one adapter file with
// tests, and the MathLive version stays pinned exactly (package.json). W0B-1 wires it into the Equation page.
export { caretOutside, keepCaretOutsideTokens, meaningAt, meaningToken, tokenSpans, type CaretDirection, type TokenSpan } from './meanings';
export { declaredNameShortcut, snappingNames } from './snap';
