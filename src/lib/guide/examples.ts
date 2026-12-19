// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideArticle, GuideExample } from '../../types/calculator';

export function getSelectedGuideExample(article: GuideArticle | undefined, index: number) {
  return article?.examples[Math.max(0, Math.min(index, article.examples.length - 1))];
}

export function exampleRows({ target }: GuideExample) {
  return target.kind === 'integration' ? [target.source] : target.rows;
}

export function copyableGuideExampleLatex(example?: GuideExample) {
  if (!example) return '';
  const { target } = example;
  const declarations = target.kind === 'equation' ? target.declarations ?? [] : [];
  return [...declarations.map(row => [row.keyword, row.main,
    'where' in row && row.where ? 'where ' + row.where : '',
    'meaning' in row ? 'meaning ' + row.meaning : '',
  ].filter(Boolean).join(' ')), ...exampleRows(example)].join('\n');
}
