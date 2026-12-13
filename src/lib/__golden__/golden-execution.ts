// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CanonicalRuntimeOutcome, TableResponse } from '../../types/calculator';
import type { CanonicalResultDocument } from '../result-contract/current';
import { executeIntegrationWithRust } from '../calculus/new-integration/engine-node';
import { DEFAULT_INTEGRATION_LIMITS } from '../calculus/new-integration/types';
import { DEFAULT_EQUATION_LIMITS } from '../new-equation/types';
import { readIntegrationPresentation } from '../result-contract/integration-presentation';
import { equationRows } from '../new-equation/testing/latex-rows';
import { executeEquationWithRust } from '../new-equation/engine-node';
import { createCanonicalRuntimeResult } from '../result-contract';
import { runGraphAnalysisRequest } from '../graphing/analysis';
import type { GoldenCase } from './golden-cases';

export type GoldenExecution = {
  outcome: CanonicalRuntimeOutcome;
  tableResponse?: TableResponse;
  /**
   * New Equation and New Integration schema-7 documents: read through their own typed answer kinds, never the
   * generic consumer (which refuses typed schema-7 kinds by design).
   */
  typed?: {
    document: CanonicalResultDocument;
    presentedText?: string;
    presentedLatex?: string;
  };
};

const typedOutcome = (document: CanonicalResultDocument) =>
  ({ kind: document.outcomeKind, canonicalResult: document }) as unknown as CanonicalRuntimeOutcome;

export async function runGoldenCase(goldenCase: GoldenCase): Promise<GoldenExecution> {
  switch (goldenCase.mode) {
    case 'new-equation': {
      // W0C-2 PARITY1: the page answers with Rust, so the goldens do too.
      const response = executeEquationWithRust({ ...equationRows(goldenCase.rows), targets: goldenCase.targets, domain: 'real',
        limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6 });
      return { outcome: typedOutcome(response.document), typed: { document: response.document, presentedText: response.presentations?.exact?.plainText } };
    }
    case 'new-integration': {
      // Integration PORT4 G1: the app answers with Rust, so the goldens do too.
      const response = executeIntegrationWithRust({ request: { source: goldenCase.source, limits: { ...DEFAULT_INTEGRATION_LIMITS } } });
      return { outcome: typedOutcome(response.document), typed: { document: response.document, presentedLatex: readIntegrationPresentation(response.document)?.compact } };
    }
    case 'graphing': {
      const result = await runGraphAnalysisRequest(goldenCase.request);
      return { outcome: createCanonicalRuntimeResult(result.canonicalResult) };
    }
  }
}
