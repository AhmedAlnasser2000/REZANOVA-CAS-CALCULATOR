// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  useEffect,
  useRef,
  useState,
  type ComponentProps,
} from 'react';

import { NotebookMathField } from '../math-field';

type NotebookViewportMathFieldProps = ComponentProps<typeof NotebookMathField> & {
  selected: boolean;
};

export function NotebookViewportMathField({
  selected,
  ...props
}: NotebookViewportMathFieldProps) {
  const hostRef = useRef<HTMLSpanElement | null>(null);
  const [hydrated, setHydrated] = useState(
    () => typeof globalThis.IntersectionObserver === 'undefined',
  );
  // A field once drawn stays. A new formula is drawn because it is selected, and its first key takes the selection
  // away: the field was then drawn anew without the focus, and the rest of the typing was lost.
  if (selected && !hydrated) setHydrated(true);

  useEffect(() => {
    const host = hostRef.current;
    if (hydrated || !host || typeof IntersectionObserver === 'undefined') {
      return;
    }
    const root = host.closest('.notebook-rich-scroll-region');
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) {
        setHydrated(true);
        observer.disconnect();
      }
    }, {
      root,
      rootMargin: '1200px 0px',
    });
    observer.observe(host);
    return () => observer.disconnect();
  }, [hydrated]);

  return (
    <span ref={hostRef} className="notebook-math-field-viewport">
      {hydrated ? <NotebookMathField {...props} /> : (
        <span
          aria-hidden="true"
          className="notebook-deferred-math-placeholder"
          data-notebook-deferred-math="true"
        >
          {props.value || props.placeholder || 'Math'}
        </span>
      )}
    </span>
  );
}
