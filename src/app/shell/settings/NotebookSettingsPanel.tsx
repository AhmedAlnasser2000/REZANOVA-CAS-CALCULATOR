// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  NOTEBOOK_AUTOSAVE_SECONDS_OPTIONS,
  NOTEBOOK_GRID_STEP_PT_OPTIONS,
  NOTEBOOK_PERIODIC_VERSION_MINUTES_OPTIONS,
  NOTEBOOK_RETAINED_VERSION_OPTIONS,
  NOTEBOOK_RETENTION_DAYS_OPTIONS,
  type NotebookPreferences,
} from '../../../lib/notebook';
import { NumberStepper, SegmentedControl, SettingsRow, SettingsSection, ToggleRow } from './rows';

type NotebookSettingsPanelProps = {
  onChange: (preferences: NotebookPreferences) => void;
  preferences: NotebookPreferences;
};

function optionTitle(option: string) {
  return option[0].toUpperCase() + option.slice(1);
}

export function NotebookSettingsPanel({
  onChange,
  preferences,
}: NotebookSettingsPanelProps) {
  function patchSection<K extends keyof NotebookPreferences>(
    section: K,
    patch: Partial<NotebookPreferences[K]>,
  ) {
    onChange({
      ...preferences,
      [section]: {
        ...preferences[section],
        ...patch,
      },
    } as NotebookPreferences);
  }

  return (
    <>
      <SettingsSection title="New Notebooks">
        <SettingsRow label="Default view" hint="Applies to newly opened Notebook sessions only.">
          <SegmentedControl
            value={preferences.newDocuments.defaultViewMode}
            options={['print', 'draft']}
            getLabel={(option) => option === 'print' ? 'Print Layout' : 'Draft'}
            onChange={(defaultViewMode) => patchSection('newDocuments', { defaultViewMode })}
          />
        </SettingsRow>
        <SettingsRow label="Paper">
          <SegmentedControl
            value={preferences.newDocuments.paper}
            options={['a4', 'letter', 'legal']}
            getLabel={(option) => option === 'a4' ? 'A4' : option === 'letter' ? 'Letter' : 'Legal'}
            onChange={(paper) => patchSection('newDocuments', { paper })}
          />
        </SettingsRow>
        <SettingsRow label="Orientation">
          <SegmentedControl
            value={preferences.newDocuments.orientation}
            options={['portrait', 'landscape']}
            getLabel={(option) => option === 'portrait' ? 'Portrait' : 'Landscape'}
            onChange={(orientation) => patchSection('newDocuments', { orientation })}
          />
        </SettingsRow>
        <SettingsRow label="Margins">
          <SegmentedControl
            value={preferences.newDocuments.margins}
            options={['normal', 'narrow', 'moderate', 'wide']}
            getLabel={optionTitle}
            onChange={(margins) => patchSection('newDocuments', { margins })}
          />
        </SettingsRow>
        <ToggleRow label="Page numbers" checked={preferences.newDocuments.pageNumbering} onChange={(pageNumbering) => patchSection('newDocuments', { pageNumbering })} />
        <ToggleRow label="Different first page" checked={preferences.newDocuments.differentFirstPage} onChange={(differentFirstPage) => patchSection('newDocuments', { differentFirstPage })} />
      </SettingsSection>

      <SettingsSection title="Object Authoring">
        <SettingsRow label="New object placement" hint="Existing documents keep their saved placement.">
          <SegmentedControl
            value={preferences.authoring.defaultObjectPlacement}
            options={['flow', 'floating']}
            getLabel={(option) => option === 'flow' ? 'Flow' : 'Floating'}
            onChange={(defaultObjectPlacement) => patchSection('authoring', { defaultObjectPlacement })}
          />
        </SettingsRow>
        <SettingsRow label="Floating anchor">
          <SegmentedControl
            value={preferences.authoring.defaultFloatingAnchor}
            options={['paragraph', 'page']}
            getLabel={(option) => option === 'paragraph' ? 'Paragraph' : 'Page'}
            onChange={(defaultFloatingAnchor) => patchSection('authoring', { defaultFloatingAnchor })}
          />
        </SettingsRow>
        <SettingsRow label="Wrap">
          <SegmentedControl
            value={preferences.authoring.defaultWrap}
            options={['square', 'top-and-bottom', 'in-front', 'behind']}
            getLabel={(option) => ({
              behind: 'Behind',
              'in-front': 'In front',
              square: 'Square',
              'top-and-bottom': 'Top/bottom',
            }[option])}
            onChange={(defaultWrap) => patchSection('authoring', { defaultWrap })}
          />
        </SettingsRow>
        <SettingsRow label="Reference">
          <SegmentedControl
            value={preferences.authoring.defaultReference}
            options={['margins', 'page']}
            getLabel={(option) => option === 'margins' ? 'Margins' : 'Page'}
            onChange={(defaultReference) => patchSection('authoring', { defaultReference })}
          />
        </SettingsRow>
        <SettingsRow label="Default object width" hint="Points, for future floating conversions.">
          <NumberStepper
            label="Default object width"
            min={72}
            max={720}
            value={preferences.authoring.defaultObjectWidthPt}
            onChange={(defaultObjectWidthPt) => patchSection('authoring', { defaultObjectWidthPt })}
          />
        </SettingsRow>
        <SettingsRow label="Text distance" hint="Points around floating objects.">
          <NumberStepper
            label="Text distance"
            min={0}
            max={72}
            value={preferences.authoring.textDistancePt}
            onChange={(textDistancePt) => patchSection('authoring', { textDistancePt })}
          />
        </SettingsRow>
        <ToggleRow label="Guides" checked={preferences.authoring.showGuides} onChange={(showGuides) => patchSection('authoring', { showGuides })} />
        <ToggleRow label="Grid" checked={preferences.authoring.showGrid} onChange={(showGrid) => patchSection('authoring', { showGrid })} />
        <SettingsRow label="Grid step">
          <SegmentedControl
            value={preferences.authoring.gridStepPt}
            options={NOTEBOOK_GRID_STEP_PT_OPTIONS}
            getLabel={(option) => `${option} pt`}
            onChange={(gridStepPt) => patchSection('authoring', { gridStepPt })}
          />
        </SettingsRow>
        <ToggleRow label="Advanced Arrange controls" checked={preferences.authoring.advancedArrangeVisible} onChange={(advancedArrangeVisible) => patchSection('authoring', { advancedArrangeVisible })} />
      </SettingsSection>

      <SettingsSection title="Interface">
        <SettingsRow label="Initial Outline">
          <SegmentedControl
            value={preferences.interface.initialOutlineState}
            options={['open', 'collapsed']}
            getLabel={(option) => option === 'open' ? 'Open' : 'Collapsed'}
            onChange={(initialOutlineState) => patchSection('interface', { initialOutlineState })}
          />
        </SettingsRow>
        <SettingsRow label="Initial Inspector">
          <SegmentedControl
            value={preferences.interface.initialInspectorMode}
            options={['auto', 'manual', 'pinned', 'collapsed']}
            getLabel={optionTitle}
            onChange={(initialInspectorMode) => patchSection('interface', { initialInspectorMode })}
          />
        </SettingsRow>
        <SettingsRow label="Left rail default">
          <SegmentedControl
            value={preferences.interface.initialObjectsLayersState}
            options={['outline', 'objects']}
            getLabel={(option) => option === 'outline' ? 'Outline' : 'Objects'}
            onChange={(initialObjectsLayersState) => patchSection('interface', { initialObjectsLayersState })}
          />
        </SettingsRow>
        <SettingsRow label="Contextual tabs">
          <SegmentedControl
            value={preferences.interface.contextualTabs}
            options={['automatic', 'manual']}
            getLabel={(option) => option === 'automatic' ? 'Automatic' : 'Manual'}
            onChange={(contextualTabs) => patchSection('interface', { contextualTabs })}
          />
        </SettingsRow>
        <SettingsRow label="Status bar detail">
          <SegmentedControl
            value={preferences.interface.statusBarDetail}
            options={['standard', 'coordinates']}
            getLabel={(option) => option === 'standard' ? 'Standard' : 'Coordinates'}
            onChange={(statusBarDetail) => patchSection('interface', { statusBarDetail })}
          />
        </SettingsRow>
      </SettingsSection>

      <SettingsSection title="Saving and History">
        <SettingsRow label="Autosave delay">
          <SegmentedControl
            value={preferences.savingHistory.autosaveSeconds}
            options={NOTEBOOK_AUTOSAVE_SECONDS_OPTIONS}
            getLabel={(option) => `${option}s`}
            onChange={(autosaveSeconds) => patchSection('savingHistory', { autosaveSeconds })}
          />
        </SettingsRow>
        <SettingsRow label="Periodic versions">
          <SegmentedControl
            value={preferences.savingHistory.periodicVersionMinutes}
            options={NOTEBOOK_PERIODIC_VERSION_MINUTES_OPTIONS}
            getLabel={(option) => `${option} min`}
            onChange={(periodicVersionMinutes) => patchSection('savingHistory', { periodicVersionMinutes })}
          />
        </SettingsRow>
        <SettingsRow label="Retained versions">
          <SegmentedControl
            value={preferences.savingHistory.retainedVersions}
            options={NOTEBOOK_RETAINED_VERSION_OPTIONS}
            getLabel={(option) => String(option)}
            onChange={(retainedVersions) => patchSection('savingHistory', { retainedVersions })}
          />
        </SettingsRow>
        <SettingsRow label="Retention window">
          <SegmentedControl
            value={preferences.savingHistory.retentionDays}
            options={NOTEBOOK_RETENTION_DAYS_OPTIONS}
            getLabel={(option) => `${option} days`}
            onChange={(retentionDays) => patchSection('savingHistory', { retentionDays })}
          />
        </SettingsRow>
        <SettingsRow label="Large documents">
          <SegmentedControl
            value={preferences.largeDocuments.openBehavior}
            options={['ask', 'draft']}
            getLabel={(option) => option === 'ask' ? 'Ask' : 'Open Draft'}
            onChange={(openBehavior) => patchSection('largeDocuments', { openBehavior })}
          />
        </SettingsRow>
      </SettingsSection>

      <SettingsSection title="Images">
        <SettingsRow label="Default image width" hint="Points for future image insertions.">
          <NumberStepper
            label="Default image width"
            min={72}
            max={720}
            value={preferences.images.defaultWidthPt}
            onChange={(defaultWidthPt) => patchSection('images', { defaultWidthPt })}
          />
        </SettingsRow>
        <SettingsRow label="Default alignment">
          <SegmentedControl
            value={preferences.images.defaultAlignment}
            options={['left', 'center', 'right']}
            getLabel={optionTitle}
            onChange={(defaultAlignment) => patchSection('images', { defaultAlignment })}
          />
        </SettingsRow>
        <ToggleRow label="Number captions by default" checked={preferences.images.numberCaptionsByDefault} onChange={(numberCaptionsByDefault) => patchSection('images', { numberCaptionsByDefault })} />
        <SettingsRow label="Non-fatal warnings">
          <SegmentedControl
            value={preferences.images.warningMode}
            options={['confirm', 'notify']}
            getLabel={(option) => option === 'confirm' ? 'Confirm' : 'Notify'}
            onChange={(warningMode) => patchSection('images', { warningMode })}
          />
        </SettingsRow>
      </SettingsSection>

      <SettingsSection title="Export">
        <SettingsRow label="Default scope">
          <SegmentedControl
            value={preferences.export.defaultScope}
            options={['document', 'sections']}
            getLabel={(option) => option === 'document' ? 'Document' : 'Selected sections'}
            onChange={(defaultScope) => patchSection('export', { defaultScope })}
          />
        </SettingsRow>
        <ToggleRow label="Remember export choices" checked={preferences.export.rememberChoices} onChange={(rememberChoices) => patchSection('export', { rememberChoices })} />
      </SettingsSection>
    </>
  );
}
