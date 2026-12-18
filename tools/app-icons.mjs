// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// OFFLINE1 (docs/architecture/app-shell/offline1-spec.md §5): renders the web app's tab and install icons from the R
// logo, the raster master (website/source-assets/logo-transparent.png, until an SVG master is drawn; AGENTS.md's image
// rule). Chromium draws each icon on a canvas, so the result is the same on every run; the PNGs it writes in
// public/icons/ are committed. The desktop icons (src-tauri/icons/) come from the same master through `tauri icon`.
//
// Usage: node tools/app-icons.mjs [--check]   (--check fails when a committed icon differs from a fresh render)
import { createRequire } from 'node:module';
import { mkdirSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const MASTER = join(root, 'website/source-assets/logo-transparent.png');
const OUT = join(root, 'public/icons');
/** Instrument's page colour (`--surface-page`), behind the R where a platform needs a filled icon. */
export const BACKDROP = '#10191a';

/**
 * The icons: file name, size in pixels, the R's share of the side, and whether it sits on the backdrop.
 * Maskable icons keep the R inside the central 80% safe zone; Apple touch icons are filled because iOS shows
 * transparency as black.
 */
export const ICONS = [
  { file: 'favicon-32.png', size: 32, scale: 1, filled: false },
  { file: 'icon-192.png', size: 192, scale: 1, filled: false },
  { file: 'icon-512.png', size: 512, scale: 1, filled: false },
  { file: 'maskable-192.png', size: 192, scale: 0.72, filled: true },
  { file: 'maskable-512.png', size: 512, scale: 0.72, filled: true },
  { file: 'apple-touch-icon.png', size: 180, scale: 0.84, filled: true },
];

async function render() {
  const { chromium } = createRequire(import.meta.url)('playwright');
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    const master = `data:image/png;base64,${readFileSync(MASTER).toString('base64')}`;
    const rendered = {};
    for (const icon of ICONS) {
      const dataUrl = await page.evaluate(async ({ master, icon, backdrop }) => {
        const image = new Image();
        image.src = master;
        await image.decode();
        const canvas = document.createElement('canvas');
        canvas.width = icon.size;
        canvas.height = icon.size;
        const context = canvas.getContext('2d');
        context.imageSmoothingEnabled = true;
        context.imageSmoothingQuality = 'high';
        if (icon.filled) {
          context.fillStyle = backdrop;
          context.fillRect(0, 0, icon.size, icon.size);
        }
        const side = icon.size * icon.scale;
        const offset = (icon.size - side) / 2;
        context.drawImage(image, offset, offset, side, side);
        return canvas.toDataURL('image/png');
      }, { master, icon, backdrop: BACKDROP });
      rendered[icon.file] = Buffer.from(dataUrl.split(',')[1], 'base64');
    }
    return rendered;
  } finally {
    await browser.close();
  }
}

const rendered = await render();
if (process.argv.includes('--check')) {
  const stale = ICONS.filter(icon => !existsSync(join(OUT, icon.file)) || !readFileSync(join(OUT, icon.file)).equals(rendered[icon.file]));
  if (stale.length > 0) {
    console.error(`app icons out of date: ${stale.map(icon => icon.file).join(', ')} (run node tools/app-icons.mjs)`);
    process.exit(1);
  }
  console.log(`app icons: ${ICONS.length} match the R master`);
} else {
  mkdirSync(OUT, { recursive: true });
  for (const icon of ICONS) writeFileSync(join(OUT, icon.file), rendered[icon.file]);
  console.log(`app icons: wrote ${ICONS.length} files to public/icons/`);
}
