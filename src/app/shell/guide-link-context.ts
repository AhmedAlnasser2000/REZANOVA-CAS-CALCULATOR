// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { createContext } from 'react';

export const GuideLinkContext = createContext<((article: string, section?: string) => void) | null>(null);
