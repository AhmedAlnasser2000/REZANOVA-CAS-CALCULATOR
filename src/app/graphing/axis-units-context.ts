// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { createContext } from 'react';
import { PLAIN_AXES, type AxisUnits } from '../../lib/graphing/axes/units';

/** The person's choice for the numbers of the axes, from Settings to every graph; `onChange` is absent outside the app's own pages. */
export const GraphAxisUnitsContext = createContext<{ units: AxisUnits; onChange?: (units: AxisUnits) => void }>({ units: PLAIN_AXES });
