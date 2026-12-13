// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * Stylesheet lint (TOOLCHAIN1, 2026-12-04). The recommended set only: invalid CSS, duplicates, unknown properties,
 * selectors and units. The theme token contract's colour rules are not here: one gate counts raw colours, gradients,
 * shadows and blurs, `npm run test:colour-literals` (G2 THEME1; tools/colour-literals-core.mjs), because two counters
 * would drift apart. The website lints its own stylesheets.
 *
 * stylelint-suppressions.json records the 386 findings in existing stylesheets (372 selector-order, 11 duplicate
 * selectors, 3 deprecated properties); it only shrinks. Reordering selectors changes the cascade, so G2 THEME1 fixes
 * them as it converts each stylesheet, then runs `npx stylelint ... --suppress` to prune. The suppressions feature is
 * marked experimental in stylelint 18.
 *
 * @type {import('stylelint').Config}
 */
export default {
  extends: ['stylelint-config-recommended'],
  ignoreFiles: ['dist/**', 'website/**', 'node_modules/**', 'src-tauri/target/**', 'crates/target/**', 'playground/**'],
};
