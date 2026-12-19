// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  Component,
  forwardRef,
  useEffect,
  useImperativeHandle,
  useLayoutEffect,
  useRef,
  type ReactNode,
} from 'react';
import type {
  MathfieldElement,
  VirtualKeyboardLayout,
} from 'mathlive';
import {
  canonicalizeMathInput,
  normalizeLiveInputOperatorLatex,
} from '../lib/input/input-canonicalization';
import type { ModeId } from '../types/calculator';
import {
  shouldHandlePlainEnter,
  shouldHandlePlainMathOperator,
  shouldHandlePlainSpace,
} from './math-editor-keyflow';
import { buildInlineShortcutOverrides } from './math-editor-shortcuts';
import { useEditorAnalysisControl } from '../lib/editor/editor-analysis-control';
import { readMathClipboard, readMathClipboardEvent } from '../lib/clipboard';
import { mathFieldPlaceholder } from './math-field-placeholder';
import { takeFocusAtOnce } from '../lib/mathlive-ext/adapter';
import { isPhone, mathKeyboardPolicy } from '../lib/device/phone';
import { phoneKeyboardLayouts, type PhoneExtra } from '../lib/virtual-keyboard/phone-layout';
import { installPhoneKeyboardTip } from '../lib/virtual-keyboard/phone-keyboard-tip';
import { attachPhoneKeyboard, setPhoneKeyboardTrace } from '../lib/virtual-keyboard/phone-keyboard-open';
import { attachPhoneSwipe } from '../lib/virtual-keyboard/phone-field-swipe';
import { withoutMathDelimiters } from '../lib/virtual-keyboard/pasted-math-text';
// TEMPORARY (test build only): the #kbd-debug on-screen log; this import and its one call go before merging.
import { installPhoneKeyboardDebug } from '../lib/virtual-keyboard/phone-keyboard-debug';

type MathEditorProps = {
  value: string;
  onChange: (latex: string) => void;
  onSubmit?: () => void;
  onFocus?: (field: MathfieldElement) => void;
  onBlur?: () => void;
  className?: string;
  dataTestId?: string;
  readOnly?: boolean;
  /** Readable words, shown as text. Never LaTeX. */
  placeholder?: string;
  /** A math example such as `x^2`, or `\text{…}` mixed with math. */
  placeholderLatex?: string;
  keyboardLayouts?: readonly VirtualKeyboardLayout[];
  /** The extra names this field's workspace reads, for the phone keyboard's long-press keys (OFFLINE1 decisions 23–24). */
  phoneExtras?: readonly PhoneExtra[];
  modeId?: ModeId;
  shortcutProfile?: 'default' | 'graphing';
  screenHint?: string;
  onPasteCanonicalize?: (
    text: string,
  ) => string | null | undefined | Promise<string | null | undefined>;
  /**
   * Report the field's own LaTeX, not a normalised copy (W0B-1 WIRING1): the Equation page binds exactly this text,
   * and the binder's positions refer to it.
   */
  rawValue?: boolean;
};

type MathEditorContainmentProps = {
  children: ReactNode;
  onRestart?: () => void;
  resetKey?: number;
};

type MathEditorContainmentState = {
  error: Error | null;
};

export class MathEditorContainment extends Component<
  MathEditorContainmentProps,
  MathEditorContainmentState
> {
  state: MathEditorContainmentState = {
    error: null,
  };

  static getDerivedStateFromError(error: Error): MathEditorContainmentState {
    return { error };
  }

  componentDidUpdate(previousProps: MathEditorContainmentProps) {
    if (previousProps.resetKey !== this.props.resetKey && this.state.error) {
      this.setState({ error: null });
    }
  }

  render() {
    if (this.state.error) {
      return (
        <div
          className="math-editor-containment-fallback"
          data-testid="math-editor-containment-fallback"
          role="alert"
        >
          <span>Editor crashed.</span>
          {this.props.onRestart ? (
            <button type="button" onClick={this.props.onRestart}>
              Restart Editor
            </button>
          ) : null}
        </div>
      );
    }

    return this.props.children;
  }
}

/**
 * Sets the keyboard's pages, but only when they differ from the ones it has. Setting them makes MathLive take its
 * keyboard down and build it again, and a field takes focus many times while it is typed into (PHONE-KEYBOARD-FIX).
 * MathLive keeps its own copy of the list, holding the same items.
 */
function setKeyboardPages(pages: readonly VirtualKeyboardLayout[]) {
  const board = window.mathVirtualKeyboard;
  const current: readonly unknown[] = board.layouts ?? [];
  if (current.length !== pages.length || pages.some((page, index) => current[index] !== page)) board.layouts = pages;
  if (board.editToolbar !== 'default') board.editToolbar = 'default';
}

function configureVirtualKeyboard(layouts: readonly VirtualKeyboardLayout[] | undefined, phoneExtras?: readonly PhoneExtra[]) {
  if (typeof window === 'undefined' || !window.mathVirtualKeyboard) {
    return;
  }

  // On a phone every field gets the phone pages (OFFLINE1 decisions 21–25): a whole equation on the first page, and
  // the field's functions and operators on the second. A field without pages of its own gets the shared ones.
  if (isPhone()) {
    // phone-layout.ts describes MathLive's layout shape with its own types (it must not import MathLive's).
    setKeyboardPages(phoneKeyboardLayouts(layouts, phoneExtras) as readonly VirtualKeyboardLayout[]);
    installPhoneKeyboardTip();
    return;
  }

  if (!layouts) {
    return;
  }

  setKeyboardPages(layouts);
}

const configuredLinearAlgebraMenuFields = new WeakSet<MathfieldElement>();

function configureLinearAlgebraMatrixMenu(field: MathfieldElement) {
  if (configuredLinearAlgebraMenuFields.has(field)) return;
  const menuItems: MathfieldElement['menuItems'] | undefined = field.menuItems;
  if (!menuItems) return;
  const items = menuItems.map((item) => {
    if (!('submenu' in item) || !('id' in item) || item.id !== 'insert-matrix') return item;
    return {
      ...item,
      submenu: item.submenu.map((cell) => {
        if (!('onMenuSelect' in cell) || !/^insert-matrix-\d+x\d+$/u.test(cell.id ?? '')) {
          return cell;
        }
        return {
          ...cell,
          onMenuSelect: (selection: Parameters<NonNullable<typeof cell.onMenuSelect>>[0]) => {
            cell.onMenuSelect?.(selection);
            const range = field.selection.ranges[0];
            if (range && !field.selectionIsCollapsed) {
              field.selection = range[0];
              field.executeCommand('moveToNextPlaceholder');
            }
          },
        };
      }),
    };
  });
  field.menuItems = items;
  configuredLinearAlgebraMenuFields.add(field);
}

const MathEditorInner = forwardRef<MathfieldElement, MathEditorProps>(
  function MathEditorInner(
    {
      value,
      onChange,
      onSubmit,
      onFocus,
      onBlur,
      className,
      dataTestId,
      readOnly = false,
      placeholder,
      placeholderLatex,
      keyboardLayouts,
      phoneExtras,
      modeId,
      shortcutProfile,
      screenHint,
      onPasteCanonicalize,
      rawValue = false,
    },
    forwardedRef,
  ) {
    const elementRef = useRef<MathfieldElement | null>(null);
    const hasSyncedValueRef = useRef(false);
    // Callers pass inline callbacks; reading them through a ref keeps a parent
    // re-render from reconfiguring the field, which makes MathLive re-typeset.
    const callbacksRef = useRef({ keyboardLayouts, onBlur, onChange, onFocus, onPasteCanonicalize, onSubmit, phoneExtras, rawValue });
    useLayoutEffect(() => {
      callbacksRef.current = { keyboardLayouts, onBlur, onChange, onFocus, onPasteCanonicalize, onSubmit, phoneExtras, rawValue };
    });

    useImperativeHandle(forwardedRef, () => elementRef.current as MathfieldElement, []);

    useLayoutEffect(() => {
      const field = elementRef.current;
      if (!field) {
        return;
      }

      field.readOnly = readOnly;
      field.smartFence = true;
      field.smartSuperscript = false;
      field.inlineShortcuts = buildInlineShortcutOverrides(field.inlineShortcuts, {
        modeId,
        profile: shortcutProfile,
        screenHint,
      });
      const shownPlaceholder = mathFieldPlaceholder({ text: placeholder, latex: placeholderLatex });
      field.placeholder = shownPlaceholder.latex;
      field.setAttribute('data-placeholder', shownPlaceholder.readable);
      field.mathVirtualKeyboardPolicy = mathKeyboardPolicy();
      if (modeId === 'matrix' || modeId === 'vector') {
        configureLinearAlgebraMatrixMenu(field);
      }

      const handleInput = () => {
        const rawLatex = field.getValue('latex');
        callbacksRef.current.onChange(callbacksRef.current.rawValue ? rawLatex : normalizeLiveInputOperatorLatex(rawLatex));
      };

      const handleFocus = () => {
        // A phone may have turned since the field was set up; the policy follows it (OFFLINE1 §6).
        field.mathVirtualKeyboardPolicy = mathKeyboardPolicy();
        configureVirtualKeyboard(callbacksRef.current.keyboardLayouts, callbacksRef.current.phoneExtras);
        callbacksRef.current.onFocus?.(field);
      };

      const handleBlur = () => callbacksRef.current.onBlur?.();

      // On a phone the on-screen keyboard's Enter submits too (OFFLINE1 decision 21): MathLive announces it with a
      // `beforeinput` of type insertLineBreak (documented), and the keyboard then closes so the answer is in view.
      // A real Enter key raises both events; it submits once.
      let lineBreakSubmitted = false;
      const handleBeforeInput = (event: Event) => {
        if ((event as InputEvent).inputType !== 'insertLineBreak' || !isPhone() || !callbacksRef.current.onSubmit) return;
        lineBreakSubmitted = true;
        setTimeout(() => { lineBreakSubmitted = false; }, 0);
        callbacksRef.current.onSubmit();
        window.mathVirtualKeyboard?.hide();
      };

      const handleKeydown = (event: KeyboardEvent) => {
        if (shouldHandlePlainEnter(event)) {
          event.preventDefault();
          if (!lineBreakSubmitted) callbacksRef.current.onSubmit?.();
          return;
        }

        if (shouldHandlePlainSpace(event)) {
          event.preventDefault();
          field.insert('\\quad');
          return;
        }

        if (shouldHandlePlainMathOperator(event)) {
          event.preventDefault();
          field.insert(event.key);
        }
      };

      /** Pasted plain text as this field reads it: through the page's own reading of pastes, where it has one. */
      const readPastedText = (text: string): string | Promise<string> => {
        const { onPasteCanonicalize } = callbacksRef.current;
        if (onPasteCanonicalize) {
          const canonicalized = onPasteCanonicalize(text);
          return canonicalized instanceof Promise
            ? canonicalized.then((resolved) => resolved ?? text).catch(() => text)
            : canonicalized ?? text;
        }
        if (modeId) {
          const canonicalized = canonicalizeMathInput(text, { mode: modeId, screenHint, liveAssist: true });
          return canonicalized.ok ? canonicalized.canonicalLatex : text;
        }
        return text;
      };

      const handlePaste = (event: ClipboardEvent) => {
        const readResult = readMathClipboardEvent(event);
        const text = readResult.ok ? readResult.canonicalLatex : readResult.textFallback;
        if (!text?.trim()) {
          return;
        }

        const hasCanonicalEnvelope = readResult.ok && readResult.source !== 'text';
        const nextLatex = hasCanonicalEnvelope ? text : readPastedText(text);
        if (nextLatex instanceof Promise) {
          event.preventDefault();
          void nextLatex.then((latex) => field.insert(latex));
          return;
        }
        // Text that needs nothing from us is left to MathLive's own paste.
        if (!hasCanonicalEnvelope && nextLatex === text) {
          return;
        }

        event.preventDefault();
        field.insert(nextLatex);
      };

      // The phone edit bar's Paste (OFFLINE1 decision 30). MathLive's own paste command inserts clipboard text as it
      // is, `$$ … $$` marks included, wherever the browser has no scripted paste; so the clipboard is read through the
      // app's clipboard library and the text goes the way a pasted text goes.
      const pasteFromClipboard = () => {
        void readMathClipboard().then(async (read) => {
          // Refused by the browser or the user, or nothing to paste.
          if (!read.ok) return;
          if (read.source !== 'text') {
            field.insert(read.canonicalLatex);
            return;
          }
          const plain = withoutMathDelimiters(read.canonicalLatex);
          if (plain) field.insert(await readPastedText(plain));
        });
      };

      // Keys typed right after a click, Shift+Enter or a slot opening reach this field, not the page or the field before.
      const giveBackFocus = takeFocusAtOnce(field);
      // On a phone, touching the field opens the keyboard and the keys stay with it (PHONE-KEYBOARD-FIX).
      // A sweep across the field only scrolls it; a long press selects. Wired before the keyboard's own listeners.
      const detachPhoneSwipe = attachPhoneSwipe(field, { paste: pasteFromClipboard });
      const detachPhoneKeyboard = attachPhoneKeyboard(field);
      installPhoneKeyboardDebug(setPhoneKeyboardTrace);
      field.addEventListener('input', handleInput);
      field.addEventListener('focus', handleFocus);
      field.addEventListener('blur', handleBlur);
      field.addEventListener('beforeinput', handleBeforeInput);
      field.addEventListener('keydown', handleKeydown);
      field.addEventListener('paste', handlePaste);

      return () => {
        giveBackFocus();
        detachPhoneKeyboard();
        detachPhoneSwipe();
        field.removeEventListener('input', handleInput);
        field.removeEventListener('focus', handleFocus);
        field.removeEventListener('blur', handleBlur);
        field.removeEventListener('beforeinput', handleBeforeInput);
        field.removeEventListener('keydown', handleKeydown);
        field.removeEventListener('paste', handlePaste);
      };
    }, [modeId, placeholder, placeholderLatex, readOnly, screenHint, shortcutProfile]);

    useEffect(() => {
      const field = elementRef.current;
      if (!field) {
        return;
      }

      if (!hasSyncedValueRef.current || field.getValue('latex') !== value) {
        field.setValue(value);
        hasSyncedValueRef.current = true;
      }
    }, [value]);

    useEffect(() => {
      const field = elementRef.current;
      if (!field || document.activeElement !== field) {
        return;
      }

      configureVirtualKeyboard(keyboardLayouts, phoneExtras);
    }, [keyboardLayouts, phoneExtras]);

    return (
      <math-field
        className={className}
        data-testid={dataTestId}
        tabIndex={readOnly ? -1 : 0}
        ref={(node: MathfieldElement | null) => {
          elementRef.current = node;
        }}
      />
    );
  },
);

export const MathEditor = forwardRef<MathfieldElement, MathEditorProps>(
  function MathEditor(props, forwardedRef) {
    const editorControl = useEditorAnalysisControl();

    return (
      <MathEditorContainment
        onRestart={editorControl.restartEditor}
        resetKey={editorControl.generation}
      >
        <MathEditorInner
          key={editorControl.generation}
          {...props}
          ref={forwardedRef}
        />
      </MathEditorContainment>
    );
  },
);
