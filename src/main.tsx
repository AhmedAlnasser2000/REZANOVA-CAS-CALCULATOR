// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// First, before anything can write HTML: the page's Trusted Types policies (TRUSTED-TYPES1).
import './lib/security/install.ts'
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
import { currentTabSession, startTabSession } from './app/runtime/tab-session-window.ts'
import { saveWhenDesktopCloses } from './app/runtime/desktop-close.ts'
import { AppCrashBoundary } from './app/shell/AppCrashBoundary.tsx'
import { configureMathLiveRuntime, warmMathLiveTypesetting } from './mathlive-runtime.ts'
import { browserOfflineAppHost, isTauriHost, startOfflineApp } from './lib/pwa/offline-app.ts'
import { keepIosFromZoomingIntoFields } from './lib/device/apple.ts'
import { watchForFreezes } from './lib/freeze-watch/watch-page.ts'

if (isTauriHost(window)) {
  document.title = 'REZANOVA CAS'
  void saveWhenDesktopCloses()
}

configureMathLiveRuntime()
keepIosFromZoomingIntoFields(document, navigator)
warmMathLiveTypesetting()
// The offline web app (OFFLINE1): production web builds only; development and the Tauri app have no service worker.
if (import.meta.env.PROD) startOfflineApp(browserOfflineAppHost())

// The tabs open before are found first, so the app is drawn with them (APP-FRAME1).
void startTabSession().then(() => {
  createRoot(document.getElementById('root')!).render(
    <StrictMode>
      <AppCrashBoundary onStopped={() => currentTabSession().markStopped()}>
        <App />
      </AppCrashBoundary>
    </StrictMode>,
  )
  // Built apps only: a breakpoint in development looks like a frozen page.
  if (import.meta.env.PROD) void watchForFreezes(isTauriHost(window))
})
