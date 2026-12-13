// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '@fontsource/fira-sans-condensed/400.css'
import '@fontsource/fira-sans-condensed/600.css'
import '@fontsource/ibm-plex-mono/400.css'
import 'mathlive'
import 'mathlive/static.css'
import 'mathlive/fonts.css'
import './styles/themes/instrument.css'
import './index.css'
import App from './App.tsx'
import { configureMathLiveRuntime, warmMathLiveTypesetting } from './mathlive-runtime.ts'

configureMathLiveRuntime()
warmMathLiveTypesetting()

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
