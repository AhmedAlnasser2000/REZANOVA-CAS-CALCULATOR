// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { isNativeUiScaleHost, UI_SCALE_STEPS } from '../runtime/ui-scale-policy';
import {
  BookOpen,
  ChartSpline,
  CheckCircle2,
  CircleGauge,
  Languages,
  Monitor,
  Pi,
  Shield,
  Sigma,
  SlidersHorizontal,
  type LucideIcon,
} from 'lucide-react';
import { useState } from 'react';
import { Dropdown } from '../../components/Dropdown';
import { MathStatic } from '../../components/MathStatic';
import { usePhoneLayout } from '../../lib/device/phone-layout';
import { clampApproxDigits, formatApproxNumber } from '../../lib/display/numeric-output';
import { normalizeSymbolicDisplayLatex } from '../../lib/display/symbolic-display';
import { listLanguageMetadata } from '../../lib/language';
import { useLanguage } from '../../lib/language/language-context';
import { isTauriHost } from '../../lib/pwa/offline-app';
import type {
  MathNotationDisplay,
  OutputStyle,
  Settings,
  SettingsPatch,
} from '../../types/calculator';
import { EquationSettingsPanel } from './settings/EquationSettingsPanel';
import { DesktopUpdatesPanel } from './settings/DesktopUpdatesPanel';
import { OfflineStatusPanel } from './settings/OfflineStatusPanel';
import { GraphingSettingsPanel } from './settings/GraphingSettingsPanel';
import { NotebookSettingsPanel } from './settings/NotebookSettingsPanel';
import { NumberStepper, SegmentedControl, SettingsRow, SettingsSection, ToggleRow } from './settings/rows';

type SettingsPageProps = {
  /** Where the page opens. */
  initialCategoryId?: SettingsCategoryId;
  settings: Settings;
  onPatch: (patch: SettingsPatch) => void;
  onClearHistory: () => void;
  /** How many closed tabs the "+" list still offers. */
  closedTabCount?: number;
  onForgetClosedTabs?: () => void;
  onResetCalculatorMemory: () => void;
};

export type SettingsCategoryId =
  | 'general'
  | 'display'
  | 'math'
  | 'runtime'
  | 'notebook'
  | 'equation'
  | 'graphing'
  | 'privacy'
  | 'language';

type SettingsCategory = {
  id: SettingsCategoryId;
  icon: LucideIcon;
  label: string;
};

const OUTPUT_OPTIONS: OutputStyle[] = ['exact', 'decimal', 'both'];
const MATH_NOTATION_OPTIONS: MathNotationDisplay[] = ['rendered', 'plainText', 'latex'];
const SYMBOLIC_DISPLAY_OPTIONS: Array<Settings['symbolicDisplayMode']> = ['roots', 'powers', 'auto'];
const NOTATION_OPTIONS: Array<Settings['numericNotationMode']> = ['decimal', 'scientific', 'auto'];
const SCIENTIFIC_STYLE_OPTIONS: Array<Settings['scientificNotationStyle']> = ['times10', 'e'];
const MIN_CALCULATOR_MEMORY_AUTOSAVE_SECONDS = 20;
const SYMBOLIC_PREVIEW_INPUT_LATEX = '\\left(\\sqrt{x}\\right)^{\\frac{1}{3}}';

function formatScale(value: number) {
  return `${value}%`;
}

function symbolicPreviewLatex(settings: Settings) {
  return normalizeSymbolicDisplayLatex(SYMBOLIC_PREVIEW_INPUT_LATEX, settings)
    ?? '\\sqrt[3]{\\sqrt{x}}';
}

function ScaleControl({
  label,
  onChange,
  value,
}: {
  label: string;
  onChange: (value: Settings['mathScale']) => void;
  value: Settings['mathScale'];
}) {
  return (
    <div className="settings-page-scale-control">
      <input
        aria-label={label}
        type="range"
        min={100}
        max={145}
        step={15}
        value={value}
        onChange={(event) => onChange(Number(event.currentTarget.value) as Settings['mathScale'])}
      />
      <strong>{formatScale(value)}</strong>
    </div>
  );
}

/** The app's native zoom steps (desktop); a browser zooms with its own controls instead. */
function UiScaleControl({ hint, label, onChange, value }: {
  hint: string;
  label: string;
  onChange: (value: Settings['uiScale']) => void;
  value: Settings['uiScale'];
}) {
  if (!isNativeUiScaleHost()) return <p className="settings-page-hint" data-testid="settings-ui-scale-browser-hint">{hint}</p>;
  const index = Math.max(0, UI_SCALE_STEPS.indexOf(value));
  return (
    <div className="settings-page-scale-control">
      <input
        aria-label={label}
        aria-valuetext={formatScale(value)}
        type="range"
        min={0}
        max={UI_SCALE_STEPS.length - 1}
        step={1}
        value={index}
        onChange={(event) => onChange(UI_SCALE_STEPS[Number(event.currentTarget.value)] ?? 100)}
      />
      <strong>{formatScale(value)}</strong>
    </div>
  );
}

/** What the settings beside it do to an answer. */
function ResultPreview({ settings }: { settings: Settings }) {
  return (
    <aside className="settings-page-preview" data-testid="settings-live-preview">
      <h2>Live Preview</h2>
      <p>An answer with the settings you have now.</p>
      <dl>
        <dt>Solve</dt>
        <dd><MathStatic latex="x^3=2" /></dd>
        {settings.outputStyle === 'decimal' ? null : <><dt>Exact</dt><dd data-testid="settings-preview-exact"><MathStatic latex={'x=\\sqrt[3]{2}'} /></dd></>}
        {settings.outputStyle === 'exact' ? null : <><dt>Decimal</dt><dd data-testid="settings-preview-decimal">x ≈ {formatApproxNumber(Math.cbrt(2), settings)}</dd></>}
        <dt>A large number</dt>
        <dd data-testid="settings-preview-number">{formatApproxNumber(1234567.891234, settings)}</dd>
      </dl>
    </aside>
  );
}

export function SettingsPage({
  initialCategoryId = 'general',
  settings,
  onPatch,
  onClearHistory,
  closedTabCount = 0,
  onForgetClosedTabs,
  onResetCalculatorMemory,
}: SettingsPageProps) {
  const { strings } = useLanguage();
  const settingsText = strings.settings;
  const languageOptions = listLanguageMetadata();
  const [activeCategoryId, setActiveCategoryId] = useState<SettingsCategoryId>(initialCategoryId);

  const categories: SettingsCategory[] = [
    { icon: SlidersHorizontal, id: 'general', label: 'General' },
    { icon: Monitor, id: 'display', label: 'Display' },
    { icon: Pi, id: 'math', label: 'Math' },
    { icon: CircleGauge, id: 'runtime', label: 'Runtime' },
    { icon: BookOpen, id: 'notebook', label: 'Notebook' },
    { icon: Sigma, id: 'equation', label: 'Equation' },
    { icon: ChartSpline, id: 'graphing', label: 'Graphing' },
    { icon: Shield, id: 'privacy', label: 'Privacy' },
    { icon: Languages, id: 'language', label: 'Language' },
  ];
  const phone = usePhoneLayout() !== null;
  const activeCategory = categories.find((category) => category.id === activeCategoryId)
    ?? categories[0];

  const approxDigits = clampApproxDigits(settings.approxDigits);
  const symbolicPreviewSummary = settings.flattenNestedRootsWhenSafe
    ? settingsText.previews.symbolicSummary.flattenedRoots
    : settings.symbolicDisplayMode === 'roots'
      ? settingsText.previews.symbolicSummary.nestedRoots
      : settings.symbolicDisplayMode === 'powers'
        ? settingsText.previews.symbolicSummary.powers
        : settingsText.previews.symbolicSummary.auto;
  const autosaveSeconds = Math.max(
    MIN_CALCULATOR_MEMORY_AUTOSAVE_SECONDS,
    settings.calculatorMemoryAutosaveIntervalSeconds,
  );

  function renderGeneral() {
    return (
      <>
        <SettingsSection title="Interface Behavior">
          <SettingsRow
            label={settingsText.fields.outputStyle}
            hint="Controls the preferred result card emphasis."
          >
            <SegmentedControl
              value={settings.outputStyle}
              options={OUTPUT_OPTIONS}
              getLabel={(option) => settingsText.options.outputStyle[option]}
              onChange={(option) => onPatch({ outputStyle: option })}
            />
          </SettingsRow>
          <ToggleRow label={settingsText.fields.historyEnabled} hint="Saved for the History page. No current workspace writes History yet." checked={settings.historyEnabled} onChange={(checked) => onPatch({ historyEnabled: checked })} />
          <ToggleRow label={settingsText.fields.detailedFacts} hint={settingsText.help.detailedFacts} checked={settings.detailedFactsEnabled} onChange={(checked) => onPatch({ detailedFactsEnabled: checked })} />
        </SettingsSection>
        <SettingsSection title="Runtime Status">
          <div className="settings-page-status-row">
            <CheckCircle2 aria-hidden="true" size={18} />
            <span>All engines operational</span>
            <small>Desktop preview</small>
          </div>
        </SettingsSection>
        <SettingsSection title={strings.shell.offline.statusTitle}>
          <OfflineStatusPanel />
        </SettingsSection>
        {isTauriHost(window) ? <DesktopUpdatesPanel settings={settings} onPatch={onPatch} /> : null}
      </>
    );
  }

  function renderDisplay() {
    return (
      <SettingsSection title="Appearance">
        <SettingsRow label={settingsText.fields.uiScale}>
          <UiScaleControl
            hint={settingsText.fields.uiScaleBrowserHint}
            label={settingsText.fields.uiScale}
            value={settings.uiScale}
            onChange={(value) => onPatch({ uiScale: value })}
          />
        </SettingsRow>
        <SettingsRow label={settingsText.fields.mathSize}>
          <ScaleControl
            label={settingsText.fields.mathSize}
            value={settings.mathScale}
            onChange={(value) => onPatch({ mathScale: value })}
          />
        </SettingsRow>
        <SettingsRow label={settingsText.fields.resultSize}>
          <ScaleControl
            label={settingsText.fields.resultSize}
            value={settings.resultScale}
            onChange={(value) => onPatch({ resultScale: value })}
          />
        </SettingsRow>
        <ToggleRow label={settingsText.fields.highContrast} checked={settings.highContrast} onChange={(checked) => onPatch({ highContrast: checked })} />
        <SettingsRow label={settingsText.fields.mathNotation}>
          <SegmentedControl
            value={settings.mathNotationDisplay}
            options={MATH_NOTATION_OPTIONS}
            getLabel={(option) => settingsText.options.mathNotation[option]}
            onChange={(option) => onPatch({ mathNotationDisplay: option })}
          />
        </SettingsRow>
      </SettingsSection>
    );
  }

  function renderMath() {
    return (
      <>
        <SettingsSection title="Mathematics">
          <SettingsRow label={settingsText.fields.approximateDigits}>
            <NumberStepper
              label={settingsText.fields.approximateDigits}
              min={0}
              max={20}
              value={approxDigits}
              onChange={(value) => onPatch({ approxDigits: clampApproxDigits(value) })}
            />
          </SettingsRow>
          <SettingsRow label={settingsText.fields.notation}>
            <SegmentedControl
              value={settings.numericNotationMode}
              options={NOTATION_OPTIONS}
              getLabel={(option) => settingsText.options.numericNotation[option]}
              onChange={(option) => onPatch({ numericNotationMode: option })}
            />
          </SettingsRow>
          <SettingsRow label={settingsText.fields.scientificFormat}>
            <SegmentedControl
              value={settings.scientificNotationStyle}
              options={SCIENTIFIC_STYLE_OPTIONS}
              getLabel={(option) => settingsText.options.scientificStyle[option]}
              onChange={(option) => onPatch({ scientificNotationStyle: option })}
            />
          </SettingsRow>
        </SettingsSection>
        <SettingsSection title="Symbolic Display">
          <SettingsRow label={settingsText.fields.powerRootStyle}>
            <SegmentedControl
              value={settings.symbolicDisplayMode}
              options={SYMBOLIC_DISPLAY_OPTIONS}
              getLabel={(option) => settingsText.options.symbolicDisplay[option]}
              onChange={(option) => onPatch({ symbolicDisplayMode: option })}
            />
          </SettingsRow>
          <ToggleRow label={settingsText.fields.flattenNestedRootsWhenSafe} checked={settings.flattenNestedRootsWhenSafe} onChange={(checked) => onPatch({ flattenNestedRootsWhenSafe: checked })} />
          <div className="settings-page-symbolic-preview" data-testid="settings-symbolic-preview-result">
            <span>{settingsText.previews.previewInput}</span>
            <div className="settings-page-symbolic-preview-math">
              <MathStatic latex={SYMBOLIC_PREVIEW_INPUT_LATEX} />
            </div>
            <span>{settingsText.previews.previewOutput}</span>
            <div className="settings-page-symbolic-preview-math">
              <MathStatic latex={symbolicPreviewLatex(settings)} />
            </div>
            <p>{symbolicPreviewSummary}</p>
          </div>
        </SettingsSection>
      </>
    );
  }

  function renderRuntime() {
    return (
      <>
        <SettingsSection title="Calculator Memory">
          <ToggleRow label={settingsText.fields.saveCalculatorMemory} checked={settings.calculatorMemoryEnabled} onChange={(checked) => onPatch({ calculatorMemoryEnabled: checked })} />
          <SettingsRow label={settingsText.fields.autosaveMode}>
            <SegmentedControl
              value={settings.calculatorMemoryAutosaveMode}
              options={['settled', 'interval']}
              getLabel={(option) => settingsText.options.calculatorMemoryAutosaveMode[option]}
              onChange={(option) => onPatch({ calculatorMemoryAutosaveMode: option })}
            />
          </SettingsRow>
          <SettingsRow label={settingsText.fields.autosaveInterval}>
            <NumberStepper
              label={settingsText.fields.autosaveInterval}
              min={MIN_CALCULATOR_MEMORY_AUTOSAVE_SECONDS}
              value={autosaveSeconds}
              onChange={(value) => onPatch({
                calculatorMemoryAutosaveIntervalSeconds: Math.max(
                  MIN_CALCULATOR_MEMORY_AUTOSAVE_SECONDS,
                  value,
                ),
              })}
            />
          </SettingsRow>
          <div className="settings-page-actions">
            <button type="button" className="settings-page-action is-danger" onClick={onResetCalculatorMemory}>
              {settingsText.actions.resetCalculatorMemory}
            </button>
          </div>
        </SettingsSection>
        <SettingsSection title="Runtime Status">
          <div className="settings-page-status-row">
            <CheckCircle2 aria-hidden="true" size={18} />
            <span>All engines operational</span>
            <small>Last checked in this session</small>
          </div>
        </SettingsSection>
      </>
    );
  }

  function renderPrivacy() {
    return (
      <>
        <SettingsSection title="Open Tabs">
          <ToggleRow
            label={settingsText.fields.rememberTabs}
            hint="Your tabs and what is in them come back the next time you open the app. They stay in this browser on this device. When this is off, the app starts with one empty tab."
            checked={settings.rememberTabs}
            onChange={(checked) => onPatch({ rememberTabs: checked })}
          />
          <div className="settings-page-actions">
            <button type="button" className="settings-page-action is-danger" disabled={closedTabCount === 0} onClick={onForgetClosedTabs}>
              {settingsText.actions.forgetClosedTabs}
            </button>
          </div>
        </SettingsSection>
        <SettingsSection title="History Records">
          <ToggleRow label={settingsText.fields.historyEnabled} checked={settings.historyEnabled} onChange={(checked) => onPatch({ historyEnabled: checked })} />
          <SettingsRow
            label={settingsText.fields.historyPageNotation}
            hint="How the rows on the History page show their mathematics."
            testId="history-page-notation-control"
          >
            <SegmentedControl
              value={settings.historyPageNotationMode}
              options={MATH_NOTATION_OPTIONS}
              getLabel={(option) => settingsText.options.mathNotation[option]}
              onChange={(option) => onPatch({ historyPageNotationMode: option })}
            />
          </SettingsRow>
        </SettingsSection>
        <SettingsSection title="Local Data">
          <ToggleRow label={settingsText.fields.saveCalculatorMemory} checked={settings.calculatorMemoryEnabled} onChange={(checked) => onPatch({ calculatorMemoryEnabled: checked })} />
          <p className="settings-page-note">
            History and calculator memory are stored locally for this preview build.
          </p>
          <div className="settings-page-actions">
            <button type="button" className="settings-page-action is-danger" onClick={onClearHistory}>
              {settingsText.actions.resetHistory}
            </button>
            <button type="button" className="settings-page-action is-danger" onClick={onResetCalculatorMemory}>
              {settingsText.actions.resetCalculatorMemory}
            </button>
          </div>
        </SettingsSection>
      </>
    );
  }

  function renderNotebook() {
    return (
      <NotebookSettingsPanel
        preferences={settings.notebook}
        onChange={(notebook) => onPatch({ notebook })}
      />
    );
  }

  function renderLanguage() {
    return (
      <SettingsSection title="Language">
        <SettingsRow label={settingsText.fields.language}>
          <SegmentedControl
            value={settings.languageCode}
            options={languageOptions.map((language) => language.code)}
            getLabel={(option) =>
              languageOptions.find((language) => language.code === option)?.label ?? option}
            onChange={(option) => onPatch({ languageCode: option })}
          />
        </SettingsRow>
        <p className="settings-page-note">
          {settingsText.help.language} Arabic/right-to-left localization remains a later milestone.
        </p>
      </SettingsSection>
    );
  }

  function renderActiveContent() {
    switch (activeCategory.id) {
      case 'display':
        return renderDisplay();
      case 'math':
        return renderMath();
      case 'runtime':
        return renderRuntime();
      case 'notebook':
        return renderNotebook();
      case 'equation':
        return (
          <EquationSettingsPanel
            hiddenRules={settings.equationHiddenRules}
            onHiddenRulesChange={(equationHiddenRules) => onPatch({ equationHiddenRules })}
          />
        );
      case 'graphing':
        return (
          <GraphingSettingsPanel
            axisUnits={settings.graphAxes}
            gpuRendering={settings.graphGpuRendering}
            horizonLine={settings.graphHorizonLine}
            onAxisUnitsChange={(graphAxes) => onPatch({ graphAxes })}
            onHorizonLineChange={(graphHorizonLine) => onPatch({ graphHorizonLine })}
            onGpuRenderingChange={(graphGpuRendering) => onPatch({ graphGpuRendering })}
            onThreeControlsChange={(graph3dControls) => onPatch({ graph3dControls })}
            threeControls={settings.graph3dControls}
          />
        );
      case 'privacy':
        return renderPrivacy();
      case 'language':
        return renderLanguage();
      case 'general':
      default:
        return renderGeneral();
    }
  }

  return (
    <section className="app-page app-page--settings" data-testid="settings-page">
      <div className="settings-page-workbench">
        <aside className="settings-page-nav" aria-label="Settings categories">
          {phone ? <Dropdown aria-label="Settings section" className="settings-page-section-choice" onChange={setActiveCategoryId}
            options={categories.map(({ id, label }) => ({ value: id, label }))} value={activeCategory.id} /> : <>
          <h1>{settingsText.title}</h1>
          <div className="settings-page-nav-items">
            {categories.map((category) => {
              const Icon = category.icon;
              return (
                <button
                  key={category.id}
                  type="button"
                  className={category.id === activeCategory.id ? 'is-active' : ''}
                  data-testid={`settings-category-${category.id}`}
                  onClick={() => setActiveCategoryId(category.id)}
                >
                  <Icon aria-hidden="true" size={17} />
                  <span>{category.label}</span>
                </button>
              );
            })}
          </div></>}
        </aside>

        <main className="settings-page-main" data-testid="settings-active-category">
          {phone ? null : <h2>{activeCategory.label}</h2>}
          <div>{renderActiveContent()}</div>
        </main>

        {activeCategory.id === 'general' || activeCategory.id === 'math' ? <ResultPreview settings={settings} /> : null}
      </div>
      <footer className="app-page-shell-footer">
        <span><CheckCircle2 aria-hidden="true" size={14} /> Ready</span>
        <span>Workspace: Settings</span>
      </footer>
    </section>
  );
}
