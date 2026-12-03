import { validateRepoCiGateAlignment } from './ci-gate-alignment-core.mjs';

const result = validateRepoCiGateAlignment();

console.log(
  `CI gate alignment is valid (${result.staticGateCount} static gates plus workspace canaries; `
    + `${result.heavyTestCount} Integration kernel test files in the slow lane, ${result.slowTestCount} of them slow cases run on their own).`,
);
