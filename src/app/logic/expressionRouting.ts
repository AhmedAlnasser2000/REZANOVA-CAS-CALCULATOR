import type { ModeId } from '../../types/calculator';
import { canonicalizeMathInput } from '../../lib/input/input-canonicalization';
import { isCalculusMode } from '../../lib/calculus/calculus-identity';
import { readMathClipboard } from '../../lib/clipboard';

/**
 * The calculator shell's Paste action. Old Calculus is the only shell workspace left with an editor (G1 STRIP1,
 * 2026-12-04); anywhere else the pasted math goes to `loadLatexIntoEditor`, which refuses it with a notice.
 */
type PasteIntoEditorDeps = {
  isLauncherOpen: boolean;
  currentMode: ModeId;
  activeFieldRef: { current: { focus?: (options?: FocusOptions) => void; insert: (text: string) => void } | null };
  setClipboardNotice: (notice: string) => void;
  loadLatexIntoEditor: (latex: string) => void;
  screenHint?: string;
  readClipboard?: typeof readMathClipboard;
};

function canonicalizePastedMathText(text: string, mode: ModeId, screenHint?: string) {
  const canonicalized = canonicalizeMathInput(text, {
    mode,
    screenHint: screenHint ?? (isCalculusMode(mode) ? 'integrals' : 'standard'),
    liveAssist: true,
  });
  return canonicalized.ok ? canonicalized.canonicalLatex : text;
}

export async function pasteIntoEditorWithDeps(deps: PasteIntoEditorDeps) {
  let readResult;
  try {
    readResult = await (deps.readClipboard ?? readMathClipboard)();
  } catch {
    deps.setClipboardNotice('Clipboard blocked');
    return;
  }
  const text = readResult.ok ? readResult.canonicalLatex : readResult.textFallback;
  if (!text?.trim()) {
    deps.setClipboardNotice(
      !readResult.ok && readResult.reason === 'blocked' ? 'Clipboard blocked' : 'Paste unavailable',
    );
    return;
  }

  try {
    const mathText = readResult.ok && readResult.source !== 'text'
      ? text
      : canonicalizePastedMathText(text, deps.currentMode, deps.screenHint);
    if (!deps.isLauncherOpen && isCalculusMode(deps.currentMode) && deps.activeFieldRef.current) {
      deps.activeFieldRef.current.focus?.({ preventScroll: true });
      deps.activeFieldRef.current.insert(mathText);
      deps.setClipboardNotice('Pasted into editor');
      return;
    }

    deps.loadLatexIntoEditor(mathText);
  } catch {
    deps.setClipboardNotice('Clipboard blocked');
  }
}
