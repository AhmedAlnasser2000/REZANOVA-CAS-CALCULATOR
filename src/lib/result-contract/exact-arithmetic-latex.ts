// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export function exactSymbolLatex(name: string): string {
  if (['alpha', 'beta', 'gamma', 'delta', 'epsilon', 'zeta', 'eta', 'theta', 'iota', 'kappa', 'lambda', 'mu', 'nu', 'xi', 'rho', 'sigma', 'tau', 'upsilon', 'phi', 'chi', 'psi', 'omega'].includes(name)) return `\\${name}`;
  const match = /^([A-Za-z]+)_([0-9]+)$/.exec(name);
  return match ? `${match[1]}_{${match[2]}}` : name.length === 1 ? name : `\\mathrm{${name.replaceAll('_', '\\_')}}`;
}
