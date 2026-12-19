// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export {
  DEFAULT_LANGUAGE_CODE,
  type LanguageCode,
} from './types';
export {
  getLanguageCatalog,
  getLanguageMetadata,
  isSupportedLanguageCode,
  listLanguageMetadata,
  resolveLanguageCode,
} from './registry';
export {
  getLanguageCatalogValidationIssues,
  validateLanguageCatalog,
} from './validation';
