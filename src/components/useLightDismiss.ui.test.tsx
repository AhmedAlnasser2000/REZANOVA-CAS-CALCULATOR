// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen } from '@testing-library/react';
import { useRef, useState } from 'react';
import { describe, expect, it, vi } from 'vitest';
import { Dropdown } from './Dropdown';
import { useLightDismiss } from './useLightDismiss';

function Menu({ name }: { name: string }) {
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const layer = useRef<HTMLDivElement>(null);
  const [triggers] = useState(() => [trigger]);
  useLightDismiss({ open, onClose: () => setOpen(false), layerRef: layer, triggerRefs: triggers });
  return <div>
    <button onClick={() => setOpen((value) => !value)} ref={trigger} type="button">{name}</button>
    {open ? <div aria-label={`${name} menu`} ref={layer} role="menu"><button type="button">{name} item</button></div> : null}
  </div>;
}

function Harness({ onGraphPress }: { onGraphPress: () => void }) {
  return <>
    <Menu name="First" />
    <Menu name="Second" />
    <div data-graph-dismiss-swallow="" data-testid="graph" onPointerDown={onGraphPress} />
    <div data-testid="elsewhere" />
  </>;
}

/** A panel that holds a dropdown of the app. */
function PanelWithList() {
  const [open, setOpen] = useState(true); const trigger = useRef<HTMLButtonElement>(null); const panel = useRef<HTMLDivElement>(null); const [triggers] = useState(() => [trigger]);
  useLightDismiss({ open, onClose: () => setOpen(false), layerRef: panel, triggerRefs: triggers });
  return <><button ref={trigger} type="button">Panel</button>{open ? <div aria-label="Panel" ref={panel} role="dialog"><Dropdown aria-label="Size" onChange={() => {}} options={[{ value: 'a', label: 'A' }, { value: 'b', label: 'B' }]} value="a" /></div> : null}</>;
}

describe('useLightDismiss (GRAPHING-UI1)', () => {
  it('leaves a panel open while its own list opens and closes, and Escape closes one at a time', () => {
    render(<PanelWithList />); const list = screen.getByRole('combobox', { name: 'Size' }); fireEvent.click(list);
    expect(screen.getByRole('listbox')).toBeInTheDocument(); expect(screen.getByRole('dialog', { name: 'Panel' })).toBeInTheDocument();
    fireEvent.pointerDown(screen.getByRole('option', { name: 'B' })); fireEvent.click(screen.getByRole('option', { name: 'B' })); expect(screen.queryByRole('listbox')).toBeNull(); expect(screen.getByRole('dialog', { name: 'Panel' })).toBeInTheDocument();
    fireEvent.click(list); fireEvent.keyDown(list, { key: 'Escape' }); expect(screen.queryByRole('listbox')).toBeNull(); expect(screen.getByRole('dialog', { name: 'Panel' })).toBeInTheDocument();
    fireEvent.keyDown(list, { key: 'Escape' }); expect(screen.queryByRole('dialog', { name: 'Panel' })).toBeNull();
  });

  it('closes on an outside press but not on a press inside the menu or its trigger', () => {
    render(<Harness onGraphPress={() => {}} />);
    fireEvent.click(screen.getByRole('button', { name: 'First' }));
    fireEvent.pointerDown(screen.getByRole('button', { name: 'First item' }));
    expect(screen.getByRole('menu', { name: 'First menu' })).toBeTruthy();
    fireEvent.pointerDown(screen.getByTestId('elsewhere'));
    expect(screen.queryByRole('menu', { name: 'First menu' })).toBeNull();
  });

  it('closes on Escape and returns focus to the trigger', () => {
    render(<Harness onGraphPress={() => {}} />);
    fireEvent.click(screen.getByRole('button', { name: 'First' }));
    screen.getByRole('button', { name: 'First item' }).focus();
    fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
    expect(screen.queryByRole('menu', { name: 'First menu' })).toBeNull();
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'First' }));
  });

  it('closes when focus moves out, and keeps one menu open at a time', () => {
    render(<Harness onGraphPress={() => {}} />);
    fireEvent.click(screen.getByRole('button', { name: 'First' }));
    fireEvent.click(screen.getByRole('button', { name: 'Second' }));
    expect(screen.queryByRole('menu', { name: 'First menu' })).toBeNull();
    expect(screen.getByRole('menu', { name: 'Second menu' })).toBeTruthy();
    fireEvent.focusIn(screen.getByRole('button', { name: 'First' }));
    expect(screen.queryByRole('menu', { name: 'Second menu' })).toBeNull();
  });

  it('swallows the press that closes a menu over the graph, and lets the next one through', () => {
    const onGraphPress = vi.fn();
    render(<Harness onGraphPress={onGraphPress} />);
    fireEvent.click(screen.getByRole('button', { name: 'First' }));
    fireEvent.pointerDown(screen.getByTestId('graph'));
    expect(screen.queryByRole('menu', { name: 'First menu' })).toBeNull();
    expect(onGraphPress).not.toHaveBeenCalled();
    fireEvent.pointerDown(screen.getByTestId('graph'));
    expect(onGraphPress).toHaveBeenCalledTimes(1);
  });
});
