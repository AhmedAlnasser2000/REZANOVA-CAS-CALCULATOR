// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { DEFAULT_SETTINGS, type Settings } from '../../types/calculator';
import { getLanguageCatalog } from '../../lib/language';
import { SettingsPage } from './SettingsPage';
import '../../styles/app/shell.css';
import '../../styles/app/settings.css';

const settingsText = getLanguageCatalog('en').settings;

describe('SettingsPage', () => {
  it('renders the mock taxonomy and patches existing settings state', () => {
    const onPatch = vi.fn();

    render(
      <SettingsPage
        settings={DEFAULT_SETTINGS}
        onPatch={onPatch}
        onClearHistory={vi.fn()}
        onResetCalculatorMemory={vi.fn()}
      />,
    );

    expect(screen.getByTestId('settings-page')).toBeInTheDocument();
    expect(screen.getByTestId('settings-category-general')).toBeInTheDocument();
    expect(screen.getByTestId('settings-category-display')).toBeInTheDocument();
    expect(screen.getByTestId('settings-category-math')).toBeInTheDocument();
    expect(screen.getByTestId('settings-category-runtime')).toBeInTheDocument();
    expect(screen.getByTestId('settings-category-notebook')).toBeInTheDocument();
    expect(screen.getByTestId('settings-category-privacy')).toBeInTheDocument();
    expect(screen.getByTestId('settings-category-language')).toBeInTheDocument();
    expect(screen.getByTestId('settings-active-category')).toHaveTextContent('General');

    fireEvent.click(screen.getByRole('button', {
      name: settingsText.options.outputStyle.both,
    }));
    expect(onPatch).toHaveBeenCalledWith({ outputStyle: 'both' });

    fireEvent.click(screen.getByTestId('settings-category-display'));
    expect(screen.getByTestId('settings-active-category')).toHaveTextContent('Display');
    fireEvent.change(screen.getByLabelText(settingsText.fields.mathSize), {
      target: { value: '130' },
    });
    expect(onPatch).toHaveBeenCalledWith({ mathScale: 130 });

    fireEvent.click(screen.getByTestId('settings-category-math'));
    expect(screen.getByTestId('settings-active-category')).toHaveTextContent('Math');
    const symbolicPreview = screen.getByTestId('settings-symbolic-preview-result');
    expect(symbolicPreview).toHaveTextContent(settingsText.previews.previewInput);
    expect(symbolicPreview).toHaveTextContent(settingsText.previews.previewOutput);
    expect(symbolicPreview).toHaveTextContent(settingsText.previews.symbolicSummary.flattenedRoots);
    for (const removedLabel of ['Angle Unit', 'Equation Answer Mode', 'Exact Branch Form', 'Auto Switch to Equation']) {
      expect(screen.queryByText(removedLabel)).not.toBeInTheDocument();
    }
  });

  it('shows an answer as the settings beside it write it', () => {
    const settings: Settings = {
      ...DEFAULT_SETTINGS,
      approxDigits: 8,
      historyEnabled: false,
      outputStyle: 'both',
    };

    const page = (next: Settings) => <SettingsPage settings={next} onPatch={vi.fn()} onClearHistory={vi.fn()} onResetCalculatorMemory={vi.fn()} />;
    const { rerender } = render(page(settings));

    expect(screen.getByTestId('settings-preview-exact')).toBeInTheDocument();
    expect(screen.getByTestId('settings-preview-decimal')).toHaveTextContent('x ≈ 1.25992105');
    rerender(page({ ...settings, approxDigits: 3, outputStyle: 'decimal' }));
    expect(screen.queryByTestId('settings-preview-exact')).not.toBeInTheDocument();
    expect(screen.getByTestId('settings-preview-decimal')).toHaveTextContent('x ≈ 1.26');
    rerender(page({ ...settings, numericNotationMode: 'scientific', outputStyle: 'exact' }));
    expect(screen.queryByTestId('settings-preview-decimal')).not.toBeInTheDocument();
    expect(screen.getByTestId('settings-preview-number')).toHaveTextContent(/^1\.23456789/u);
    // It stands only beside the settings it answers to.
    fireEvent.click(screen.getByTestId('settings-category-math')); expect(screen.getByTestId('settings-live-preview')).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('settings-category-display')); expect(screen.queryByTestId('settings-live-preview')).not.toBeInTheDocument();
  });

  it('chooses how the History page writes mathematics, without asking again', () => {
    const onPatch = vi.fn();

    render(
      <SettingsPage
        settings={DEFAULT_SETTINGS}
        onPatch={onPatch}
        onClearHistory={vi.fn()}
        onResetCalculatorMemory={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByTestId('settings-category-privacy'));

    // OLD-CODE-REMOVAL removed the quick History inspector's notation with the side History panel.
    expect(screen.queryByTestId('history-inspector-notation-control')).not.toBeInTheDocument();
    expect(screen.getByText(settingsText.fields.historyPageNotation)).toBeInTheDocument();
    const notation = within(screen.getByTestId('history-page-notation-control'));
    expect(notation.getByRole('button', { name: settingsText.options.mathNotation.rendered })).toHaveAttribute('aria-pressed', 'true');
    fireEvent.click(notation.getByRole('button', { name: settingsText.options.mathNotation.latex }));
    expect(onPatch).toHaveBeenCalledExactlyOnceWith({ historyPageNotationMode: 'latex' });
    expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
  });

  it('persists Notebook preferences through the Settings page', () => {
    const onPatch = vi.fn();

    render(
      <SettingsPage
        settings={DEFAULT_SETTINGS}
        onPatch={onPatch}
        onClearHistory={vi.fn()}
        onResetCalculatorMemory={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByTestId('settings-category-notebook'));

    expect(screen.getByTestId('settings-active-category')).toHaveTextContent('Notebook');
    fireEvent.click(screen.getByRole('button', { name: 'Draft' }));
    expect(onPatch).toHaveBeenCalledWith({
      notebook: expect.objectContaining({
        newDocuments: expect.objectContaining({ defaultViewMode: 'draft' }),
      }),
    });

    fireEvent.click(screen.getByRole('button', { name: 'Floating' }));
    expect(onPatch).toHaveBeenCalledWith({
      notebook: expect.objectContaining({
        authoring: expect.objectContaining({ defaultObjectPlacement: 'floating' }),
      }),
    });

    fireEvent.click(screen.getByRole('button', { name: '1.5s' }));
    expect(onPatch).toHaveBeenCalledWith({
      notebook: expect.objectContaining({
        savingHistory: expect.objectContaining({ autosaveSeconds: 1.5 }),
      }),
    });
  });
  it('patches Graph GPU rendering from the Graphing category', async () => {
    const onPatch = vi.fn();
    render(
      <SettingsPage
        settings={{ ...DEFAULT_SETTINGS, graphGpuRendering: 'auto' } satisfies Settings}
        onPatch={onPatch}
        onClearHistory={vi.fn()}
        onResetCalculatorMemory={vi.fn()}
      />,
    );
    fireEvent.click(screen.getByTestId('settings-category-graphing'));
    const group = screen.getByRole('group', { name: 'GPU rendering' });
    expect(within(group).getByRole('button', { name: 'Auto' })).toHaveAttribute('aria-pressed', 'true');
    fireEvent.click(within(group).getByRole('button', { name: 'Off' }));
    expect(onPatch).toHaveBeenCalledWith({ graphGpuRendering: 'off' });
    expect(await screen.findByTestId('graphics-diagnostics')).toBeInTheDocument();
  });

  it('patches the light line at the horizon of 3D graphs from the Graphing category', () => {
    const onPatch = vi.fn();
    render(<SettingsPage settings={DEFAULT_SETTINGS} onPatch={onPatch} onClearHistory={vi.fn()} onResetCalculatorMemory={vi.fn()} />);
    fireEvent.click(screen.getByTestId('settings-category-graphing')); const line = screen.getByRole('switch', { name: /Light line at the horizon/u });
    expect(line).not.toBeChecked(); fireEvent.click(line); expect(onPatch).toHaveBeenCalledExactlyOnceWith({ graphHorizonLine: true });
  });

  it('patches the numbers of each graph axis from the Graphing category', () => {
    const onPatch = vi.fn();
    render(
      <SettingsPage
        settings={{ ...DEFAULT_SETTINGS, graphAxes: { x: 'pi', y: 'plain' } } satisfies Settings}
        onPatch={onPatch}
        onClearHistory={vi.fn()}
        onResetCalculatorMemory={vi.fn()}
      />,
    );
    fireEvent.click(screen.getByTestId('settings-category-graphing'));
    const axis = (name: string) => within(screen.getByRole('group', { name: `Numbers on the ${name} axis` }));
    expect(axis('x').getByRole('button', { name: 'Multiples of π' })).toHaveAttribute('aria-pressed', 'true');
    expect(axis('y').getByRole('button', { name: 'Plain numbers' })).toHaveAttribute('aria-pressed', 'true');
    // Each axis changes by itself.
    fireEvent.click(axis('y').getByRole('button', { name: 'Multiples of π' })); expect(onPatch).toHaveBeenLastCalledWith({ graphAxes: { x: 'pi', y: 'pi' } });
    fireEvent.click(axis('x').getByRole('button', { name: 'Plain numbers' })); expect(onPatch).toHaveBeenLastCalledWith({ graphAxes: { x: 'plain', y: 'plain' } });
  });

  it('hides and shows Equation warning and hint rules from the Equation category', () => {
    const onPatch = vi.fn();
    const { rerender } = render(
      <SettingsPage
        settings={{ ...DEFAULT_SETTINGS, equationHiddenRules: [] } satisfies Settings}
        onPatch={onPatch}
        onClearHistory={vi.fn()}
        onResetCalculatorMemory={vi.fn()}
      />,
    );
    fireEvent.click(screen.getByTestId('settings-category-equation'));
    const warnings = screen.getByTestId('equation-settings-warnings');
    const hints = screen.getByTestId('equation-settings-hints');
    // One switch per hideable rule, in two cards; errors have none.
    expect(within(warnings).getAllByRole('switch')).toHaveLength(11);
    expect(within(hints).getAllByRole('switch')).toHaveLength(10);
    expect(screen.queryByTestId('equation-rule-unreadable')).toBeNull();
    const caseOnly = screen.getByTestId('equation-rule-case-only');
    expect(caseOnly).toBeChecked();
    fireEvent.click(caseOnly);
    expect(onPatch).toHaveBeenLastCalledWith({ equationHiddenRules: ['case-only'] });
    rerender(
      <SettingsPage
        settings={{ ...DEFAULT_SETTINGS, equationHiddenRules: ['unused', 'case-only'] } satisfies Settings}
        onPatch={onPatch}
        onClearHistory={vi.fn()}
        onResetCalculatorMemory={vi.fn()}
      />,
    );
    expect(screen.getByTestId('equation-rule-case-only')).not.toBeChecked();
    fireEvent.click(screen.getByTestId('equation-rule-case-only'));
    expect(onPatch).toHaveBeenLastCalledWith({ equationHiddenRules: ['unused'] });
    fireEvent.click(screen.getByRole('button', { name: 'Show all' }));
    expect(onPatch).toHaveBeenLastCalledWith({ equationHiddenRules: [] });
  });

  // The probes the side Settings panel carried until OLD-CODE-REMOVAL (2026-12-04) removed it: the page has the same
  // controls.
  it('shows the English language setting and patches languageCode from the chip', () => {
    const onPatch = vi.fn();
    render(
      <SettingsPage
        settings={DEFAULT_SETTINGS}
        onPatch={onPatch}
        onClearHistory={vi.fn()}
        onResetCalculatorMemory={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByTestId('settings-category-language'));
    const languageSection = screen.getByTestId('settings-active-category');
    expect(languageSection).toHaveTextContent(settingsText.fields.language);
    expect(languageSection).toHaveTextContent(settingsText.help.language);
    fireEvent.click(within(languageSection).getByRole('button', { name: 'English' }));
    expect(onPatch).toHaveBeenCalledWith({ languageCode: 'en' });
  });

  it('offers detailed facts as an opt-in display setting', () => {
    const onPatch = vi.fn();
    render(
      <SettingsPage
        settings={DEFAULT_SETTINGS}
        onPatch={onPatch}
        onClearHistory={vi.fn()}
        onResetCalculatorMemory={vi.fn()}
      />,
    );

    const toggle = screen.getByRole('switch', { name: settingsText.fields.detailedFacts });
    expect(toggle).not.toBeChecked();
    fireEvent.click(toggle);
    expect(onPatch).toHaveBeenCalledWith({ detailedFactsEnabled: true });
  });

  it('configures calculator memory and exposes reset actions', () => {
    const onPatch = vi.fn();
    const onClearHistory = vi.fn();
    const onResetCalculatorMemory = vi.fn();
    render(
      <SettingsPage
        settings={{ ...DEFAULT_SETTINGS, calculatorMemoryAutosaveMode: 'interval' }}
        onPatch={onPatch}
        onClearHistory={onClearHistory}
        onResetCalculatorMemory={onResetCalculatorMemory}
      />,
    );

    fireEvent.click(screen.getByTestId('settings-category-runtime'));
    const runtime = screen.getByTestId('settings-active-category');
    fireEvent.click(within(runtime).getByRole('switch', { name: settingsText.fields.saveCalculatorMemory }));
    expect(onPatch).toHaveBeenCalledWith({ calculatorMemoryEnabled: !DEFAULT_SETTINGS.calculatorMemoryEnabled });
    fireEvent.change(within(runtime).getByRole('spinbutton'), { target: { value: '5' } });
    expect(onPatch).toHaveBeenCalledWith({ calculatorMemoryAutosaveIntervalSeconds: 20 });

    fireEvent.click(screen.getByTestId('settings-category-privacy'));
    const privacy = screen.getByTestId('settings-active-category');
    fireEvent.click(within(privacy).getByRole('button', { name: settingsText.actions.resetHistory }));
    fireEvent.click(within(privacy).getByRole('button', { name: settingsText.actions.resetCalculatorMemory }));
    expect(onClearHistory).toHaveBeenCalled();
    expect(onResetCalculatorMemory).toHaveBeenCalled();
  });

  it('remembers the open tabs, or not, and forgets the closed ones', () => {
    const onPatch = vi.fn(); const onForgetClosedTabs = vi.fn();
    const page = (closedTabCount: number) => <SettingsPage closedTabCount={closedTabCount} settings={DEFAULT_SETTINGS} onPatch={onPatch} onClearHistory={vi.fn()}
      onForgetClosedTabs={onForgetClosedTabs} onResetCalculatorMemory={vi.fn()} />;
    const { rerender } = render(page(2));
    fireEvent.click(screen.getByTestId('settings-category-privacy'));
    fireEvent.click(screen.getByRole('switch', { name: settingsText.fields.rememberTabs }));
    expect(onPatch).toHaveBeenLastCalledWith({ rememberTabs: false });
    fireEvent.click(screen.getByRole('button', { name: settingsText.actions.forgetClosedTabs }));
    expect(onForgetClosedTabs).toHaveBeenCalledOnce();
    rerender(page(0));
    expect(screen.getByRole('button', { name: settingsText.actions.forgetClosedTabs })).toBeDisabled();
  });

  it('patches the History setting from the General and Privacy categories', () => {
    const onPatch = vi.fn();
    render(
      <SettingsPage
        settings={DEFAULT_SETTINGS}
        onPatch={onPatch}
        onClearHistory={vi.fn()}
        onResetCalculatorMemory={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByRole('switch', { name: settingsText.fields.historyEnabled }));
    expect(onPatch).toHaveBeenLastCalledWith({ historyEnabled: !DEFAULT_SETTINGS.historyEnabled });
    fireEvent.click(screen.getByTestId('settings-category-privacy'));
    fireEvent.click(within(screen.getByTestId('settings-active-category'))
      .getByRole('switch', { name: settingsText.fields.historyEnabled }));
    expect(onPatch).toHaveBeenLastCalledWith({ historyEnabled: !DEFAULT_SETTINGS.historyEnabled });
  });

  it('names each number stepper after its setting (GUIDE7)', () => {
    const onPatch = vi.fn();
    render(<SettingsPage settings={DEFAULT_SETTINGS} onPatch={onPatch} onClearHistory={vi.fn()} onResetCalculatorMemory={vi.fn()} />);
    fireEvent.click(screen.getByTestId('settings-category-math'));
    expect(screen.getByRole('spinbutton', { name: 'Approximate digits' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Increase Approximate digits' }));
    expect(onPatch).toHaveBeenLastCalledWith(expect.objectContaining({ approxDigits: DEFAULT_SETTINGS.approxDigits + 1 }));
    expect(screen.getByRole('button', { name: 'Decrease Approximate digits' })).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('settings-category-notebook'));
    expect(screen.getByRole('button', { name: 'Increase Default object width' })).toBeInTheDocument();
    expect(screen.getByRole('spinbutton', { name: 'Text distance' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: '+' })).toBeNull();
  });
});
