// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  useRef,
  type CSSProperties,
  type HTMLAttributes,
  type ReactNode,
} from 'react';
import { createPortal } from 'react-dom';

import { useAnchoredLayer } from '../../../../components/anchored-layer';

const INHERITED_COLOR_PROPERTIES = [
  '--notebook-accent-soft',
  '--notebook-border',
  '--notebook-border-strong',
  '--page-accent',
  '--page-ink',
  '--page-muted',
  '--page-subtle',
] as const;

function triggerForLayer(id: string) {
  const triggers = [...document.querySelectorAll<HTMLElement>('[data-notebook-transient-trigger]')]
    .filter((element) => element.dataset.notebookTransientTrigger === id);
  return triggers.find((element) => element.getAttribute('aria-expanded') === 'true')
    ?? triggers.find((element) => element === document.activeElement || element.contains(document.activeElement))
    ?? triggers.at(-1)
    ?? null;
}

function copyInheritedColors(layer: HTMLElement, trigger: HTMLElement) {
  const computed = getComputedStyle(trigger);
  INHERITED_COLOR_PROPERTIES.forEach((property) => {
    layer.style.setProperty(property, computed.getPropertyValue(property));
  });
}

export function NotebookFloatingLayer({
  align = 'start',
  children,
  className,
  layerId,
  style,
  ...attributes
}: {
  align?: 'end' | 'start';
  children: ReactNode;
  layerId: string;
} & Omit<HTMLAttributes<HTMLDivElement>, 'children' | 'style'> & { style?: CSSProperties }) {
  const layerRef = useRef<HTMLDivElement | null>(null);

  useAnchoredLayer({
    align,
    findButton: () => triggerForLayer(layerId),
    gap: 8,
    layerRef,
    onPlace: (layer, trigger, side) => {
      copyInheritedColors(layer, trigger);
      layer.dataset.notebookFloatingPlacement = side;
    },
  });

  if (typeof document === 'undefined') return null;
  return createPortal(
    <div
      {...attributes}
      ref={layerRef}
      data-notebook-floating-placement="below"
      data-notebook-transient-layer={layerId}
      className={`notebook-floating-layer${className ? ` ${className}` : ''}`}
      style={{
        ...style,
        left: -10_000,
        maxHeight: 10_000,
        top: 0,
        visibility: 'hidden',
      }}
    >
      {children}
    </div>,
    document.body,
  );
}
