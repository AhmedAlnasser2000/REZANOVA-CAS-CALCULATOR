import { describe, expect, it, vi } from 'vitest';
import { pasteIntoEditorWithDeps } from './expressionRouting';

function stubClipboardText(text: string) {
  Object.defineProperty(globalThis, 'navigator', {
    value: {
      clipboard: {
        readText: vi.fn().mockResolvedValue(text),
      },
    },
    configurable: true,
  });
}

describe('expressionRouting', () => {
  it('pastes into the focused Calculus editor', async () => {
    const insert = vi.fn();
    const focus = vi.fn();
    const setClipboardNotice = vi.fn();
    stubClipboardText('\\sin\\left(30\\right)');

    await pasteIntoEditorWithDeps({
      isLauncherOpen: false,
      currentMode: 'calculus',
      activeFieldRef: { current: { focus, insert } },
      setClipboardNotice,
      loadLatexIntoEditor: vi.fn(),
    });

    expect(focus).toHaveBeenCalledWith({ preventScroll: true });
    expect(insert).toHaveBeenCalledWith('\\sin\\left(30\\right)');
    expect(setClipboardNotice).toHaveBeenCalledWith('Pasted into editor');
  });

  it('canonicalizes pasted Calculus integration function names before app paste insertion', async () => {
    const insert = vi.fn();
    stubClipboardText('xarctan(x)+x^3arctan(x)+sinh^2(x)');

    await pasteIntoEditorWithDeps({
      isLauncherOpen: false,
      currentMode: 'calculus',
      activeFieldRef: { current: { insert } },
      setClipboardNotice: vi.fn(),
      loadLatexIntoEditor: vi.fn(),
    });

    expect(insert).toHaveBeenCalledWith(
      'x\\arctan(x)+x^3\\arctan(x)+\\sinh^{2}(x)',
    );
  });

  it('uses canonical envelope LaTeX for programmatic Paste without reparsing visible notation', async () => {
    const insert = vi.fn();
    const canonicalLatex = String.raw`x^{\frac{1}{6}}`;

    await pasteIntoEditorWithDeps({
      isLauncherOpen: false,
      currentMode: 'calculus',
      activeFieldRef: { current: { insert } },
      setClipboardNotice: vi.fn(),
      loadLatexIntoEditor: vi.fn(),
      readClipboard: vi.fn().mockResolvedValue({
        ok: true,
        canonicalLatex,
        mathJson: ['Power', 'x', ['Divide', 1, 6]],
        metadata: { surface: 'display', mode: 'calculus' },
        source: 'custom-mime',
      }),
    });

    expect(insert).toHaveBeenCalledWith(canonicalLatex);
  });

  it('canonicalizes the safe text fallback when rich clipboard formats disagree', async () => {
    const insert = vi.fn();

    await pasteIntoEditorWithDeps({
      isLauncherOpen: false,
      currentMode: 'calculus',
      activeFieldRef: { current: { insert } },
      setClipboardNotice: vi.fn(),
      loadLatexIntoEditor: vi.fn(),
      readClipboard: vi.fn().mockResolvedValue({
        ok: false,
        reason: 'mismatched',
        textFallback: 'sqrt(x)+x^(1/3)',
      }),
    });

    expect(insert).toHaveBeenCalledWith('\\sqrt{x}+x^{\\frac{1}{3}}');
  });

  it('hands pasted math outside Calculus to the editor loader, which refuses it', async () => {
    const insert = vi.fn();
    const loadLatexIntoEditor = vi.fn();
    stubClipboardText('ln(x^2+1)');

    await pasteIntoEditorWithDeps({
      isLauncherOpen: false,
      currentMode: 'calculate',
      activeFieldRef: { current: { insert } },
      setClipboardNotice: vi.fn(),
      loadLatexIntoEditor,
    });

    expect(insert).not.toHaveBeenCalled();
    expect(loadLatexIntoEditor).toHaveBeenCalledWith('\\ln(x^2+1)');
  });
});
