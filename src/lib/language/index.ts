// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export {
  DEFAULT_LANGUAGE_CODE,
  SUPPORTED_LANGUAGE_CODES,
  type CommonLanguageCatalog,
  type HistoryLanguageCatalog,
  type LanguageCatalog,
  type LanguageCode,
  type LanguageDirection,
  type LanguageMetadata,
  type LanguageStringFactory,
  type SettingsLanguageCatalog,
  type ShellLanguageCatalog,
} from './types';
export {
  LANGUAGE_REGISTRY,
  getDefaultLanguageMetadata,
  getLanguageCatalog,
  getLanguageMetadata,
  isSupportedLanguageCode,
  listLanguageMetadata,
  resolveLanguageCode,
  type LanguageRegistry,
} from './registry';
export {
  getLanguageCatalogValidationIssues,
  validateLanguageCatalog,
} from './validation';
