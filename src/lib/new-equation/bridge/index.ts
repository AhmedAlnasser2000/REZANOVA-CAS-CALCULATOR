// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The bridge from the input binder's bound problem to today's solver input (W0B-1 WIRING1).
export { automaticTargets, lowerProblem, type BridgeRefusal, type EquationRow, type LoweredProblem } from './lower';
export { convert, nameOf, newContext, POSITIVE_CONSTANTS, Refusal, type ConvertContext, type LetDef, type Place } from './convert';
export { symbolName, Unnamable } from './names';
