// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { LanguageCatalog } from '../../types';
import { englishCommon } from './common';
import { englishHistory } from './history';
import { englishLanguageMetadata } from './metadata';
import { englishSettings } from './settings';
import { englishShell } from './shell';

export { englishLanguageMetadata };

export const englishLanguage = {
  metadata: englishLanguageMetadata,
  common: englishCommon,
  shell: englishShell,
  settings: englishSettings,
  history: englishHistory,
} satisfies LanguageCatalog;
