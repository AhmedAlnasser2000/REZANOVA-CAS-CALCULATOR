// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, within } from '@testing-library/react';

/** Takes an entry of the app's own dropdown, as a person does: a press on the button, then one on the entry. */
export function choose(dropdown: HTMLElement, value: string) {
  fireEvent.click(dropdown);
  const entry = within(document.getElementById(dropdown.getAttribute('aria-controls') ?? '')!).getAllByRole('option').find((option) => option.dataset.value === value);
  if (!entry) throw new Error(`"${dropdown.getAttribute('aria-label')}" has no entry "${value}"`);
  fireEvent.click(entry);
}
