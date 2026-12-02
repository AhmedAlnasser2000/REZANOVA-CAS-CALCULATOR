import { useMemo } from 'react';
import { createKeyboardContext } from '../../../lib/virtual-keyboard/capabilities';
import { buildVirtualKeyboardLayouts } from '../../../lib/virtual-keyboard/layouts';
import type { useLinearAlgebraTableShellRuntime } from '../useLinearAlgebraTableShellRuntime';
import type {
  MatrixSurfaceState,
  TableSurfaceState,
  VectorSurfaceState,
} from '../workspace-surface-state';
import {
  DEFAULT_MATRIX_A,
  DEFAULT_MATRIX_B,
  DEFAULT_VECTOR_A,
  DEFAULT_VECTOR_B,
  defaultMatrixValues,
  defaultVectorValues,
} from '../linearAlgebraRuntimeDefaults';
import {
  DEFAULT_MATRIX_LEFT_ID,
  DEFAULT_MATRIX_RIGHT_ID,
  DEFAULT_VECTOR_LEFT_ID,
  DEFAULT_VECTOR_RIGHT_ID,
} from '../../../lib/linear-algebra/named-values';
import {
  DEFAULT_TABLE_END,
  DEFAULT_TABLE_PRIMARY_LATEX,
  DEFAULT_TABLE_SECONDARY_LATEX,
  DEFAULT_TABLE_START,
  DEFAULT_TABLE_STEP,
} from '../table-defaults';
import { dormantNoop } from './dormant-shared';

type LinearAlgebraTableShellRuntime = ReturnType<typeof useLinearAlgebraTableShellRuntime>;
type LinearAlgebraTableShellRuntimeOptions = Parameters<typeof useLinearAlgebraTableShellRuntime>[0];
type LinearAlgebraRuntime = LinearAlgebraTableShellRuntime['linearAlgebraRuntime'];
type TableRuntime = LinearAlgebraTableShellRuntime['tableRuntime'];

const MATRIX_KEYBOARD_LAYOUTS = buildVirtualKeyboardLayouts(createKeyboardContext('matrix'));
const TABLE_KEYBOARD_LAYOUTS = buildVirtualKeyboardLayouts(createKeyboardContext('table'));
const VECTOR_KEYBOARD_LAYOUTS = buildVirtualKeyboardLayouts(createKeyboardContext('vector'));

const INITIAL_MATRIX_SURFACE: MatrixSurfaceState = {
  matrixA: DEFAULT_MATRIX_A,
  matrixB: DEFAULT_MATRIX_B,
  matrixValues: defaultMatrixValues(),
  activeMatrixLeftId: DEFAULT_MATRIX_LEFT_ID,
  activeMatrixRightId: DEFAULT_MATRIX_RIGHT_ID,
  matrixEditorLatex: '',
  matrixDomain: 'real',
  matrixSubstitutionMode: 'symbolic',
};

const INITIAL_VECTOR_SURFACE: VectorSurfaceState = {
  vectorA: DEFAULT_VECTOR_A,
  vectorB: DEFAULT_VECTOR_B,
  vectorValues: defaultVectorValues(),
  activeVectorLeftId: DEFAULT_VECTOR_LEFT_ID,
  activeVectorRightId: DEFAULT_VECTOR_RIGHT_ID,
  vectorEditorLatex: '',
  vectorDomain: 'real',
  vectorSubstitutionMode: 'symbolic',
};

const INITIAL_TABLE_SURFACE: TableSurfaceState = {
  tablePrimaryLatex: DEFAULT_TABLE_PRIMARY_LATEX,
  tableSecondaryLatex: DEFAULT_TABLE_SECONDARY_LATEX,
  tableSecondaryEnabled: false,
  tableStart: DEFAULT_TABLE_START,
  tableEnd: DEFAULT_TABLE_END,
  tableStep: DEFAULT_TABLE_STEP,
  tableResponse: null,
};

const TABLE_RUNTIME: TableRuntime = {
  captureTableSurfaceState: () => INITIAL_TABLE_SURFACE,
  clearTable: dormantNoop,
  restoreHistoryTableResult: dormantNoop,
  restoreTableSurfaceState: dormantNoop,
  runTableAction: dormantNoop,
  setTableEnd: dormantNoop,
  setTablePrimaryLatex: dormantNoop,
  setTableSecondaryEnabled: dormantNoop,
  setTableSecondaryLatex: dormantNoop,
  setTableStart: dormantNoop,
  setTableStep: dormantNoop,
  tableEnd: INITIAL_TABLE_SURFACE.tableEnd,
  tablePrimaryLatex: INITIAL_TABLE_SURFACE.tablePrimaryLatex,
  tableResponse: INITIAL_TABLE_SURFACE.tableResponse,
  tableSecondaryEnabled: INITIAL_TABLE_SURFACE.tableSecondaryEnabled,
  tableSecondaryLatex: INITIAL_TABLE_SURFACE.tableSecondaryLatex,
  tableStart: INITIAL_TABLE_SURFACE.tableStart,
  tableStep: INITIAL_TABLE_SURFACE.tableStep,
  toggleTableSecondary: dormantNoop,
};

const PERSISTENCE_STATE: LinearAlgebraTableShellRuntime['persistenceState'] = {
  tablePrimaryLatex: INITIAL_TABLE_SURFACE.tablePrimaryLatex,
  tableSecondaryLatex: INITIAL_TABLE_SURFACE.tableSecondaryLatex,
  tableSecondaryEnabled: INITIAL_TABLE_SURFACE.tableSecondaryEnabled,
  tableStart: INITIAL_TABLE_SURFACE.tableStart,
  tableEnd: INITIAL_TABLE_SURFACE.tableEnd,
  tableStep: INITIAL_TABLE_SURFACE.tableStep,
  matrixA: INITIAL_MATRIX_SURFACE.matrixA,
  matrixB: INITIAL_MATRIX_SURFACE.matrixB,
  matrixValues: INITIAL_MATRIX_SURFACE.matrixValues ?? [],
  activeMatrixLeftId: DEFAULT_MATRIX_LEFT_ID,
  activeMatrixRightId: DEFAULT_MATRIX_RIGHT_ID,
  matrixEditorLatex: INITIAL_MATRIX_SURFACE.matrixEditorLatex,
  vectorA: INITIAL_VECTOR_SURFACE.vectorA,
  vectorB: INITIAL_VECTOR_SURFACE.vectorB,
  vectorValues: INITIAL_VECTOR_SURFACE.vectorValues ?? [],
  activeVectorLeftId: DEFAULT_VECTOR_LEFT_ID,
  activeVectorRightId: DEFAULT_VECTOR_RIGHT_ID,
  vectorEditorLatex: INITIAL_VECTOR_SURFACE.vectorEditorLatex,
};

async function noPaste(): Promise<string | null> {
  return null;
}

async function noRun(): Promise<void> {}

/**
 * The locked Matrix, Vector and Table workspaces' stand-in (W0-PREP): the real hook's shape, its starting values,
 * no actions. Nothing here runs the linear-algebra engine, which therefore never loads at startup.
 */
export function useDormantLinearAlgebraTableShellRuntime(
  options: LinearAlgebraTableShellRuntimeOptions,
): LinearAlgebraTableShellRuntime {
  const { activeFieldRef, currentMode, isLauncherOpen, storedVariables } = options;
  const linearAlgebraRuntime = useMemo<LinearAlgebraRuntime>(() => ({
    activeMatrixLeftId: DEFAULT_MATRIX_LEFT_ID,
    activeMatrixRightId: DEFAULT_MATRIX_RIGHT_ID,
    activeVectorLeftId: DEFAULT_VECTOR_LEFT_ID,
    activeVectorRightId: DEFAULT_VECTOR_RIGHT_ID,
    addMatrixValue: () => '',
    addVectorValue: () => '',
    canonicalizeMatrixEditorPaste: noPaste,
    canonicalizeVectorEditorPaste: noPaste,
    captureMatrixSurfaceState: () => INITIAL_MATRIX_SURFACE,
    captureVectorSurfaceState: () => INITIAL_VECTOR_SURFACE,
    deleteMatrixValue: dormantNoop,
    deleteVectorValue: dormantNoop,
    duplicateMatrixValue: () => '',
    duplicateVectorValue: () => '',
    matrixA: INITIAL_MATRIX_SURFACE.matrixA,
    matrixB: INITIAL_MATRIX_SURFACE.matrixB,
    matrixDomain: 'real',
    matrixEditorLatex: INITIAL_MATRIX_SURFACE.matrixEditorLatex,
    matrixSoftActions: [],
    matrixStoredVariables: storedVariables,
    matrixSubstitutionMode: 'symbolic',
    matrixValues: PERSISTENCE_STATE.matrixValues,
    renameMatrixValue: dormantNoop,
    renameVectorValue: dormantNoop,
    resetMatrixValues: dormantNoop,
    resetVectorValues: dormantNoop,
    resizeMatrix: dormantNoop,
    resizeMatrixValueById: dormantNoop,
    resizeVector: dormantNoop,
    resizeVectorValueById: dormantNoop,
    restoreMatrixSurfaceState: dormantNoop,
    restoreVectorSurfaceState: dormantNoop,
    runMatrixAction: noRun,
    runMatrixEditorAction: noRun,
    runVectorAction: noRun,
    runVectorEditorAction: noRun,
    setActiveMatrixValueIds: dormantNoop,
    setActiveVectorValueIds: dormantNoop,
    setMatrixA: dormantNoop,
    setMatrixB: dormantNoop,
    setMatrixCell: dormantNoop,
    setMatrixDomain: dormantNoop,
    setMatrixEditorLatex: dormantNoop,
    setMatrixSubstitutionMode: dormantNoop,
    setMatrixValueCell: dormantNoop,
    setMatrixValueCellLatex: noPaste,
    setVectorA: dormantNoop,
    setVectorB: dormantNoop,
    setVectorCell: dormantNoop,
    setVectorDomain: dormantNoop,
    setVectorEditorLatex: dormantNoop,
    setVectorSubstitutionMode: dormantNoop,
    setVectorValueCell: dormantNoop,
    setVectorValueCellLatex: noPaste,
    vectorA: INITIAL_VECTOR_SURFACE.vectorA,
    vectorB: INITIAL_VECTOR_SURFACE.vectorB,
    vectorDomain: 'real',
    vectorEditorLatex: INITIAL_VECTOR_SURFACE.vectorEditorLatex,
    vectorSoftActions: [],
    vectorStoredVariables: storedVariables,
    vectorSubstitutionMode: 'symbolic',
    vectorValues: PERSISTENCE_STATE.vectorValues,
  }), [storedVariables]);

  return {
    activeExpressionLatex: '',
    buildWorkspaceHostProps: ({ onOpenGuideArticle, onOpenGuideMode }) => ({
      activeFieldRef,
      currentMode,
      isLauncherOpen,
      linearAlgebraRuntime,
      onOpenGuideArticle,
      onOpenGuideMode,
      tableKeyboardLayouts: TABLE_KEYBOARD_LAYOUTS,
      tableRuntime: TABLE_RUNTIME,
      variableMemory: storedVariables,
    }),
    captureMatrixSurfaceState: linearAlgebraRuntime.captureMatrixSurfaceState,
    captureTableSurfaceState: TABLE_RUNTIME.captureTableSurfaceState,
    captureVectorSurfaceState: linearAlgebraRuntime.captureVectorSurfaceState,
    clearActiveLinearAlgebraTableDraft: dormantNoop,
    isLinearAlgebraTableMode: currentMode === 'matrix' || currentMode === 'vector' || currentMode === 'table',
    linearAlgebraRuntime,
    loadTablePrimaryLatex: dormantNoop,
    matrixKeyboardLayouts: MATRIX_KEYBOARD_LAYOUTS,
    persistenceState: PERSISTENCE_STATE,
    resetLinearAlgebraTableRuntime: dormantNoop,
    restoreLinearAlgebraTableHistoryEntry: () => false,
    restoreMatrixSurfaceState: dormantNoop,
    restoreTableSurfaceState: dormantNoop,
    restoreVectorSurfaceState: dormantNoop,
    runMatrixAction: noRun,
    runMatrixEditorAction: noRun,
    runTableAction: dormantNoop,
    runVectorAction: noRun,
    runVectorEditorAction: noRun,
    tableKeyboardLayouts: TABLE_KEYBOARD_LAYOUTS,
    tableRuntime: TABLE_RUNTIME,
    toggleTableSecondary: dormantNoop,
    vectorKeyboardLayouts: VECTOR_KEYBOARD_LAYOUTS,
  };
}
