import type { CanonicalRuntimeOutcome, TableResponse } from '../../types/calculator';
import type { CanonicalResultDocument } from '../result-contract/current';
import { executeIntegration } from '../calculus/new-integration/service';
import { DEFAULT_INTEGRATION_LIMITS } from '../calculus/new-integration/types';
import { DEFAULT_EQUATION_LIMITS } from '../new-equation/types';
import { readIntegrationPresentation } from '../result-contract/integration-presentation';
import { executeEquation } from '../symbolic-engine/equation/service/service';
import { runCalculusCanonicalRuntimeRequest } from '../modes/calculus';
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
      const response = executeEquation({ rows: goldenCase.rows, targets: goldenCase.targets, domain: 'real',
        limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6 });
      return { outcome: typedOutcome(response.document), typed: { document: response.document, presentedText: response.presentations?.exact?.plainText } };
    }
    case 'new-integration': {
      const response = executeIntegration({ request: { source: goldenCase.source, limits: { ...DEFAULT_INTEGRATION_LIMITS } } });
      return { outcome: typedOutcome(response.document), typed: { document: response.document, presentedLatex: readIntegrationPresentation(response.document)?.compact } };
    }
    case 'calculus':
      return { outcome: await runCalculusCanonicalRuntimeRequest(goldenCase.request) };
    case 'graphing': {
      const result = await runGraphAnalysisRequest(goldenCase.request);
      return { outcome: createCanonicalRuntimeResult(result.canonicalResult) };
    }
  }
}
