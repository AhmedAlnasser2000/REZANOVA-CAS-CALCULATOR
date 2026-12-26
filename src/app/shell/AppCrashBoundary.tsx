// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { Component, type ErrorInfo, type ReactNode } from 'react';

import { englishShell } from '../../lib/language/languages/en/shell';

type Props = {
  children: ReactNode;
  /** Reloads the page; replaced in tests. */
  onReload?: () => void;
  /** Called when the app has stopped, so the next start does not open the same page in front. */
  onStopped?: () => void;
};

type State = { error: Error | null };

/**
 * The screen shown in place of the app when rendering stops on an error (OFFLINE1 spec §12). Before it, one stored
 * value that a renderer refused left a blank window with nothing to press. It sits above every provider, so it reads
 * the English strings directly: the language provider may be what stopped.
 */
export class AppCrashBoundary extends Component<Props, State> {
  state: State = { error: null };

  static getDerivedStateFromError(error: unknown): State {
    return { error: error instanceof Error ? error : new Error(String(error)) };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error('REZANOVA stopped on an error.', error, info.componentStack);
    this.props.onStopped?.();
  }

  render() {
    const { error } = this.state;
    if (!error) return this.props.children;
    const text = englishShell.crash;
    const reload = this.props.onReload ?? (() => window.location.reload());
    return (
      <div className="app-crash" role="alert" data-testid="app-crash-screen">
        <div className="app-crash-card">
          <h1>{text.title}</h1>
          <p>{text.body}</p>
          <div className="app-crash-actions">
            <button type="button" className="app-crash-primary" onClick={reload}>
              {text.reload}
            </button>
            <button type="button" onClick={() => this.setState({ error: null })}>
              {text.tryAgain}
            </button>
          </div>
          <details>
            <summary>{text.details}</summary>
            <pre>{error.message || error.name}</pre>
          </details>
        </div>
      </div>
    );
  }
}
