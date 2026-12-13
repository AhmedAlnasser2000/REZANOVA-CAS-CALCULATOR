// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Our MathLive extension package (W0A-5 MATHLIVE1; math input language spec §10). It is built on MathLive's public
// API only, and MathLive's source is never edited. If an internal is ever needed, it goes in one adapter file with
// tests, and the MathLive version stays pinned exactly (package.json). W0B-1 wires it into the Equation page.
export { caretOutside, keepCaretOutsideTokens, meaningAt, meaningToken, tokenSpans, type CaretDirection, type TokenSpan } from './meanings';
export { declaredNameShortcut, snappingNames } from './snap';
export { complete, insertCompletion, wordBeforeCaret, type Completion } from './overlay/completion';
export { MarkLayer, rangeAtPoint, readGeometry, rectOfRange, type FieldGeometry, type Mark, type MarkKind } from './overlay/layer';
export { openedMenu, openMenu, type MenuLine, type MenuLineKind, type OpenMenu } from './overlay/menu';
export { exactMeaning, plainSymbol, searchMeanings, type MeaningChoice } from './overlay/meaning-search';
export { placeAtoms, type PlacedAtom, type Rect } from './overlay/positions';
