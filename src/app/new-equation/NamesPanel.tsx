// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
import { MathStatic } from '../../components/MathStatic';
import { BinderText } from './BinderText';
import type { NameChip, Names } from './panel-model';

const Name = ({ chip }: { readonly chip: Pick<NameChip, 'display'> }) =>
  <MathStatic className="ne-chip-math" latex={chip.display} block={false} normalizeDisplay={false} />;

/**
 * The Names panel (W0B-1 WIRING1 part 1b; user decisions 2026-12-06): Solve for, then the names that may be solved
 * for instead, the parameters, the constants and the binder's readings. Solve for is today's picker, moved here: ×
 * stops solving for a name, a choosable name's chip moves it up, an empty list is allowed (PAGE-FIX), and Automatic
 * goes back to the automatic pick. A group without names is left out. Readings show only, until the native editor's menus (E2).
 */
export function NamesPanel({ names, explicit, onSolveFor, onStop, onAutomatic }: {
  readonly names: Names;
  /** Whether Solve for was chosen by hand (Automatic is then offered). */
  readonly explicit: boolean;
  readonly onSolveFor: (name: string) => void;
  readonly onStop: (name: string) => void;
  readonly onAutomatic: () => void;
}) {
  const empty = Object.values(names).every((group: readonly unknown[]) => group.length === 0);
  return <section className="ne-names" aria-labelledby="ne-names-title" data-testid="new-equation-names">
    <h2 id="ne-names-title">Names</h2>
    {empty && !explicit && <p className="ne-names-none">No names yet.</p>}
    {(names.solveFor.length > 0 || explicit) && <div className="ne-names-group" role="group" aria-label="Solve for" data-role="unknown">
      <h3>Solve for</h3>
      <div className="ne-names-chips">
        {names.solveFor.map(c => <span className="ne-chip" key={c.name} data-role="unknown"><Name chip={c} />
          <button aria-label={`Stop solving for ${c.name}`} onClick={() => onStop(c.name)}>×</button></span>)}
        {explicit && <button className="ne-link" onClick={onAutomatic}>Automatic</button>}
      </div>
    </div>}
    {names.choosable.length + names.parameters.length > 0 && <div className="ne-names-group" role="group" aria-label="Parameters" data-role="param">
      <h3>Parameters</h3>
      <div className="ne-names-chips">
        {names.choosable.map(c => <button className="ne-chip ne-chip--choosable" key={c.name} data-role="param"
          aria-label={`Solve for ${c.name}`} title={`Solve for ${c.name}`} onClick={() => onSolveFor(c.name)}><Name chip={c} /></button>)}
        {names.parameters.map(c => <span className="ne-chip" key={c.name} data-role="param" title="Declared with param"><Name chip={c} /></span>)}
      </div>
    </div>}
    {names.constants.length > 0 && <div className="ne-names-group" role="group" aria-label="Constants" data-role="constant">
      <h3>Constants</h3>
      <div className="ne-names-chips">
        {names.constants.map(c => <span className="ne-chip" key={`${c.display}:${c.meaning}`} data-role="constant"><Name chip={c} /> · {c.meaning}</span>)}
      </div>
    </div>}
    {names.readings.length > 0 && <div className="ne-names-group" role="group" aria-label="Readings" data-role="reading">
      <h3>Readings</h3>
      <div className="ne-names-chips">
        {names.readings.map(r => <span className="ne-chip ne-chip--reading" key={r.text} title={`Row ${r.row + 1}`}>
          <BinderText text={r.text} />{r.count > 1 && <span className="ne-chip-count"> ×{r.count}</span>}</span>)}
      </div>
    </div>}
  </section>;
}
