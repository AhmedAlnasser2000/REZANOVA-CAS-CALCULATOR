// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideArticle, GuideExample } from '../../../types/calculator';

type GuideExampleDraft = Omit<GuideExample, 'steps'> & { steps?: string[] };
type GuideArticleDraft = Omit<GuideArticle, 'whatItIs' | 'howToUse' | 'examples'> & {
  whatItIs?: string[];
  whatItMeans?: string[];
  howToUse?: string[];
  examples: GuideExampleDraft[];
};

function defineGuideExample(example: GuideExampleDraft): GuideExample {
  return {
    steps: example.steps ?? [],
    ...example,
  };
}

function defineGuideArticle(article: GuideArticleDraft): GuideArticle {
  return {
    whatItIs: article.whatItIs ?? [article.summary],
    howToUse: article.howToUse ?? [],
    ...article,
    examples: article.examples.map(defineGuideExample),
  };
}

export type { GuideArticleDraft, GuideExampleDraft };
export { defineGuideArticle, defineGuideExample };
