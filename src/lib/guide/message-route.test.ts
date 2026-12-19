// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { GUIDE_ARTICLES } from './content';
import { MESSAGE_LINKS } from './coverage';
import { messageRoute } from './message-route';

it('routes a message by containment within its own scope', () => {
  expect(messageRoute('1 incompatible History record was removed.', 'shell')).toEqual({article:'history', section:'notices'});
  expect(messageRoute('3 incompatible History records were removed.', 'shell')).toEqual({article:'history', section:'notices'});
  expect(messageRoute('Verification failed — this answer was withdrawn.', 'equation')).toEqual({article:'answer', section:'status'});
  expect(messageRoute('Verification failed', 'integration')).toEqual({article:'integration-help', section:'verification'});
  expect(messageRoute('Verification failed – this answer was withdrawn.', 'equation')?.section).toBe('status');
  expect(messageRoute('Verification failed', 'graphing')).toBeUndefined();
  expect(messageRoute('Nothing routed here', 'notebook')).toBeUndefined();
});

it('prefers the longest routed message the text contains', () => {
  expect(messageRoute('Verification failed — the computed answer was withdrawn.', 'integration'))
    .toEqual({article:'integration-help', section:'verification'});
  expect(messageRoute('Save failed', 'notebook')).toEqual({article:'library', section:'failures'});
});

it('gives every route a scope and a section that exists', () => {
  const scopes = new Set(['equation', 'graphing', 'integration', 'notebook', 'shell', 'editor']);
  expect(MESSAGE_LINKS).toHaveLength(28);
  for (const [message, path, scope] of MESSAGE_LINKS) {
    expect(scopes.has(scope), message).toBe(true);
    const [articleId, sectionId] = path.split('/');
    const article = GUIDE_ARTICLES.find(a => a.id === articleId);
    expect(article?.sections.some(s => s.id === sectionId), message).toBe(true);
  }
});
