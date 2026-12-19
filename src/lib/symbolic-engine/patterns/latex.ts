// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { ComputeEngine } from '@cortex-js/compute-engine';

const ce = new ComputeEngine();

export function boxLatex(node: unknown) {
  return ce.box(node as Parameters<typeof ce.box>[0]).latex;
}

export function wrapGroupedLatex(latex: string) {
  if (/^[-+]?\w+(?:\^\{?[-+]?\d+\}?)?$/.test(latex)) {
    return latex;
  }

  if (/^\\(?:sin|cos|tan|cot|sec|csc|ln|log|arcsin|arccos|arctan|arcsec|arccsc|arccot|mathrm\{arsinh\}|mathrm\{arcosh\}|mathrm\{artanh\})\\left\(.+\\right\)(?:\^\{?[-+]?\d+\}?)?$/.test(latex)) {
    return latex;
  }

  return `\\left(${latex}\\right)`;
}
