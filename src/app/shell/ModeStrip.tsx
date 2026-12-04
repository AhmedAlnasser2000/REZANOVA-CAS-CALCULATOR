/* eslint-disable @typescript-eslint/no-explicit-any */
import { isCalculusMode } from '../../lib/calculus/calculus-identity';
import { useLanguage } from '../../lib/language/language-context';

type ModeStripProps = Record<string, any>;

/**
 * The calculator shell's top strip. Its developer-only mode tabs list the shell modes left after G1 STRIP1
 * (2026-12-04), Guide and old Calculus; the angle-unit, auto-Equation and complex-domain quick toggles went with
 * their settings.
 */

function ModeStrip({
  MODE_LABELS,
  currentMode,
  historyOpen,
  isLauncherOpen,
  ooeDiagnosticsEnabled,
  ooeDiagnosticsOpen,
  openCalculusScreen,
  openGuideHome,
  patchSettings,
  runtimeLabel,
  setMode,
  settings,
  settingsOpen,
  showModeTabs,
  toggleHistoryPanel,
  toggleOoeDiagnosticsPanel,
  toggleSettingsPanel,
  toggleVariablesPanel,
  variablesOpen,
}: ModeStripProps) {
  const { strings } = useLanguage();
  const modeText = strings.shell.modeStrip;
  const outputStyleLabel = `Display ${String(settings.outputStyle).charAt(0).toUpperCase()}${String(settings.outputStyle).slice(1)}`;

  return (
  <header className="mode-strip">
    {showModeTabs ? (
      <div className="mode-tabs">
        {(['guide', 'calculus']).map((mode: string) => (
          <button
            key={mode}
            className={mode === currentMode || (mode === 'calculus' && isCalculusMode(currentMode)) ? 'is-active' : ''}
            onClick={() => {
              if (mode === 'guide') {
                openGuideHome();
                return;
              }
              openCalculusScreen('home');
              setMode(mode);
            }}
          >
            {MODE_LABELS[mode]}
          </button>
        ))}
      </div>
    ) : (
      <div className="mode-strip-spacer" />
    )}
    <div className="mode-strip-utility">
      <button
        className={currentMode === 'guide' ? 'is-active' : ''}
        aria-pressed={currentMode === 'guide'}
        data-testid="guide-toggle"
        title={modeText.guideTitle}
        onClick={openGuideHome}
      >
        {modeText.guide}
      </button>
      <button
        className={settingsOpen ? 'is-active' : ''}
        aria-pressed={settingsOpen}
        data-testid="settings-toggle"
        title={modeText.settingsTitle}
        onClick={toggleSettingsPanel}
      >
        {modeText.settings}
      </button>
      <button
        className={variablesOpen ? 'is-active' : ''}
        aria-pressed={variablesOpen}
        data-testid="variables-toggle"
        title={modeText.variablesTitle}
        onClick={toggleVariablesPanel}
        disabled={isLauncherOpen || currentMode === 'guide'}
      >
        {modeText.variables}
      </button>
      {ooeDiagnosticsEnabled ? (
        <button
          className={ooeDiagnosticsOpen ? 'is-active' : ''}
          aria-pressed={ooeDiagnosticsOpen}
          data-testid="ooe-diagnostics-toggle"
          title={modeText.ooeDiagnosticsTitle}
          onClick={toggleOoeDiagnosticsPanel}
        >
          {modeText.ooeDiagnostics}
        </button>
      ) : null}
    </div>
    <div className="status-pills">
      <button
        aria-label={`Output style: ${outputStyleLabel}`}
        data-testid="quick-setting-output-style"
        title={`Output style: ${outputStyleLabel}`}
        onClick={() =>
          patchSettings({
            outputStyle:
              settings.outputStyle === 'both'
                ? 'exact'
                : settings.outputStyle === 'exact'
                  ? 'decimal'
                  : 'both',
          })
        }
      >
        {outputStyleLabel}
      </button>
      <button
        data-testid="history-toggle"
        onClick={toggleHistoryPanel}
        disabled={isLauncherOpen || currentMode === 'guide'}
      >
        {historyOpen ? modeText.hideHistory : modeText.showHistory}
      </button>
      <span>{runtimeLabel}</span>
    </div>
  </header>


  );
}

export { ModeStrip };
