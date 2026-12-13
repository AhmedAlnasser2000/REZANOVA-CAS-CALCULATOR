// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import browserslist from 'browserslist'
import { browserslistToTargets } from 'lightningcss'
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

/**
 * The browser target, from `package.json`'s `browserslist` (TOOLCHAIN1, 2026-12-04): JavaScript lowering, CSS
 * minification and Lightning CSS all read this one list. It is Vite's widely-available baseline written out, so the
 * output keeps its meaning; G2 THEME1 raises it when it adopts newer CSS, after probing WebKitGTK (floor 2.52, the
 * Linux desktop app) and Chromium.
 */
const browsers = browserslist()

function buildTargets(queries: string[]): string[] {
  const lowest = new Map<string, number>()
  for (const entry of queries) {
    const [family, versions] = entry.split(' ')
    const name = family === 'ios_saf' ? 'ios' : family
    const version = Number.parseFloat(versions.split('-')[0])
    if (!Number.isFinite(version)) continue
    lowest.set(name, Math.min(lowest.get(name) ?? Infinity, version))
  }
  return [...lowest].map(([name, version]) => `${name}${version}`)
}

/** One named chunk per heavy vendor family; feature-local dependencies stay with their features. */
const vendorChunk = (name: string, packages: string, priority: number) => ({
  name,
  test: new RegExp(`[\\\\/]node_modules[\\\\/](?:${packages})[\\\\/]`),
  priority,
})

// https://vite.dev/config/
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  css: {
    lightningcss: {
      targets: browserslistToTargets(browsers),
    },
  },
  build: {
    manifest: true,
    target: buildTargets(browsers),
    // Vendor chunks are intentionally larger than app chunks; app chunk budgets
    // are enforced by tools/report-bundle-size.mjs.
    chunkSizeWarningLimit: 1800,
    rolldownOptions: {
      output: {
        // Required with includeDependenciesRecursively: false below; without it modules can run before the modules
        // they depend on (the app crashed at startup).
        strictExecutionOrder: true,
        codeSplitting: {
          // A group takes only the modules it matches. Taking their dependencies too (Rolldown's default) moved a
          // dependency shared with startup code into the Notebook editor chunk and made that chunk eager.
          includeDependenciesRecursively: false,
          groups: [
            { name: 'feature-guide-content', test: /[\\/]src[\\/]lib[\\/]guide[\\/]content[\\/]selectors\.ts$/, priority: 100 },
            vendorChunk('vendor-react', 'react|react-dom|scheduler', 90),
            vendorChunk('vendor-mathlive', 'mathlive', 80),
            vendorChunk('vendor-compute-engine', '@cortex-js[\\\\/]compute-engine', 70),
            vendorChunk('vendor-notebook-editor', '@tiptap|@remirror|prosemirror-[^\\\\/]+', 60),
            vendorChunk('vendor-document-export', 'docx|jszip', 50),
            vendorChunk('vendor-tauri', '@tauri-apps', 40),
            vendorChunk('vendor-zod', 'zod', 30),
            // Leave feature-local dependencies to Rolldown. A catch-all vendor chunk makes one eager dependency pull
            // unrelated lazy surfaces into the HTML entry's static closure.
          ],
        },
      },
    },
  },
  server: {
    host: '0.0.0.0',
    port: 1420,
    strictPort: true,
  },
  preview: {
    host: '0.0.0.0',
    port: 4173,
    strictPort: true,
  },
})
