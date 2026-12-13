// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import js from '@eslint/js'
import globals from 'globals'
import reactHooks from 'eslint-plugin-react-hooks'
import reactRefresh from 'eslint-plugin-react-refresh'
import tseslint from 'typescript-eslint'
import { defineConfig, globalIgnores } from 'eslint/config'

export default defineConfig([
  globalIgnores(['dist', 'website/**', 'src-tauri/target', '.task_tmp/**', 'playground/sources/mirrors/**']),
  {
    files: ['**/*.{ts,tsx}'],
    extends: [
      js.configs.recommended,
      tseslint.configs.recommended,
      reactHooks.configs.flat.recommended,
      reactRefresh.configs.vite,
    ],
    languageOptions: {
      ecmaVersion: 2020,
      globals: globals.browser,
    },
  },
  {
    files: ['src/**/*.{ts,tsx}'],
    rules: {
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            'playground',
            'playground/**',
            '../playground',
            '../playground/**',
            '../../playground',
            '../../playground/**',
            '../../../playground',
            '../../../playground/**',
            '../../../../playground',
            '../../../../playground/**',
            '../../../../../playground',
            '../../../../../playground/**',
            // The prototype pages (W0A-5) use product code; product code never uses them.
            'prototypes',
            'prototypes/**',
            '../prototypes/**',
            '../../prototypes/**',
            '../../../prototypes/**',
            '../../../../prototypes/**',
            '../../../../../prototypes/**',
          ],
        },
      ],
    },
  },
])
