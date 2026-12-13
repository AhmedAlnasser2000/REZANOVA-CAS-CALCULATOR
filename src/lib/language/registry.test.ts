// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { englishLanguage, englishLanguageMetadata } from './languages/en';
import {
  DEFAULT_LANGUAGE_CODE,
  getLanguageCatalog,
  getLanguageMetadata,
  isSupportedLanguageCode,
  listLanguageMetadata,
  resolveLanguageCode,
} from './index';

describe('language registry', () => {
  it('detects supported codes and resolves unknown inputs to English', () => {
    expect(isSupportedLanguageCode('en')).toBe(true);
    expect(isSupportedLanguageCode('ar')).toBe(false);
    expect(isSupportedLanguageCode(null)).toBe(false);

    expect(resolveLanguageCode('en')).toBe('en');
    expect(resolveLanguageCode('ar')).toBe(DEFAULT_LANGUAGE_CODE);
    expect(resolveLanguageCode(undefined)).toBe(DEFAULT_LANGUAGE_CODE);
  });

  it('resolves the English catalog and metadata', () => {
    expect(getLanguageCatalog('en')).toBe(englishLanguage);
    expect(getLanguageMetadata('en')).toEqual(englishLanguageMetadata);
    expect(listLanguageMetadata()).toEqual([englishLanguageMetadata]);
  });

  it('falls back to English for unknown codes and invalid registry entries', () => {
    const invalidRegistry = {
      en: {
        metadata: {
          code: 'en',
          label: 'Broken English',
          direction: 'ltr',
        },
      },
    };

    expect(getLanguageCatalog('missing')).toBe(englishLanguage);
    expect(getLanguageCatalog('en', invalidRegistry)).toBe(englishLanguage);
    expect(getLanguageMetadata('en', invalidRegistry)).toEqual(englishLanguageMetadata);
    expect(listLanguageMetadata(invalidRegistry)).toEqual([englishLanguageMetadata]);
  });

  it('keeps dynamic entries as typed functions for titles and counts', () => {
    expect(englishLanguage.shell.workspaceTabs.closeTab('Equation')).toBe('Close Equation');
    expect(englishLanguage.shell.workspaceTabs.openActionsFor('Graph')).toBe(
      'Open actions for Graph',
    );
    expect(englishLanguage.shell.workspaceTabs.otherTabsActiveWorkCloseMessage(1)).toBe(
      '1 other tab has active work. Cancel jobs before closing?',
    );
    expect(englishLanguage.history.pending.tabLabel('Equation scratch')).toBe(
      'Tab: Equation scratch',
    );
  });

});
