// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { englishLanguage } from './languages/en';
import {
  getLanguageCatalogValidationIssues,
  validateLanguageCatalog,
} from './index';

describe('language catalog validation', () => {
  it('accepts the canonical English catalog', () => {
    expect(validateLanguageCatalog(englishLanguage)).toBe(true);
    expect(getLanguageCatalogValidationIssues(englishLanguage)).toEqual([]);
  });

  it('rejects missing catalog surfaces', () => {
    const candidate = {
      ...englishLanguage,
      history: undefined,
    };

    expect(validateLanguageCatalog(candidate)).toBe(false);
    expect(getLanguageCatalogValidationIssues(candidate)).toContain(
      'history must be an object',
    );
  });

  it('rejects invalid metadata direction', () => {
    const candidate = {
      ...englishLanguage,
      metadata: {
        ...englishLanguage.metadata,
        direction: 'sideways',
      },
    };

    expect(validateLanguageCatalog(candidate)).toBe(false);
    expect(getLanguageCatalogValidationIssues(candidate)).toContain(
      'metadata.direction must be ltr or rtl',
    );
  });

  it('rejects missing dynamic string functions', () => {
    const candidate = {
      ...englishLanguage,
      shell: {
        ...englishLanguage.shell,
        workspaceTabs: {
          ...englishLanguage.shell.workspaceTabs,
          closeTab: 'Close',
        },
      },
    };

    expect(validateLanguageCatalog(candidate)).toBe(false);
    expect(getLanguageCatalogValidationIssues(candidate)).toContain(
      'shell.workspaceTabs.closeTab must be a function',
    );
  });

});
