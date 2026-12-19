// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { AppCrashBoundary } from './AppCrashBoundary';

let broken = true;

function Page() {
  if (broken) throw new Error('Invalid URL: javascript:1');
  return <p>the app</p>;
}

describe('the crash screen (OFFLINE1 spec §12)', () => {
  afterEach(() => { cleanup(); broken = true; vi.restoreAllMocks(); });

  it('shows the app untouched while nothing fails', () => {
    broken = false;
    render(<AppCrashBoundary><Page /></AppCrashBoundary>);
    expect(screen.getByText('the app')).toBeTruthy();
    expect(screen.queryByTestId('app-crash-screen')).toBeNull();
  });

  it('replaces a render error with a message, the reason and a Reload button', () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    const onReload = vi.fn();
    render(<AppCrashBoundary onReload={onReload}><Page /></AppCrashBoundary>);

    const crash = screen.getByTestId('app-crash-screen');
    expect(crash.getAttribute('role')).toBe('alert');
    expect(crash.textContent).toContain('Something went wrong');
    expect(crash.textContent).toContain('Your saved work is still on this device.');
    expect(crash.textContent).toContain('Invalid URL: javascript:1');

    fireEvent.click(screen.getByRole('button', { name: 'Reload' }));
    expect(onReload).toHaveBeenCalledTimes(1);
  });

  it('Try again draws the app again, and returns to the message if it still fails', () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    render(<AppCrashBoundary><Page /></AppCrashBoundary>);

    fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
    expect(screen.getByTestId('app-crash-screen')).toBeTruthy();

    broken = false;
    fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
    expect(screen.getByText('the app')).toBeTruthy();
    expect(screen.queryByTestId('app-crash-screen')).toBeNull();
  });
});
