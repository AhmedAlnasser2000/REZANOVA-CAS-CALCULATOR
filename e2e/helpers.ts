import type { Page } from '@playwright/test';
import { expect } from '@playwright/test';

export async function setMathFieldLatex(page: Page, latex: string, testId = 'main-editor') {
  const editor = page.getByTestId(testId);
  await editor.waitFor();
  await editor.evaluate((element, nextLatex) => {
    const field = element as HTMLElement & { setValue: (value: string) => void };
    field.focus();
    field.dispatchEvent(new Event('focus', { bubbles: false, composed: true }));
    field.setValue(nextLatex as string);
    field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  }, latex);
}

export async function getMathFieldLatex(page: Page, testId = 'main-editor') {
  const editor = page.getByTestId(testId);
  await editor.waitFor();
  return editor.evaluate((element) => {
    const field = element as HTMLElement & { getValue?: (format?: string) => string };
    return typeof field.getValue === 'function' ? field.getValue('latex') : '';
  });
}

export async function closeSidePanelIfOpen(page: Page) {
  const backdrop = page.getByTestId('side-surface-overlay-backdrop');
  if (await backdrop.isVisible()) {
    if (await backdrop.getAttribute('data-motion-phase') !== 'exiting') {
      try {
        await backdrop.click({ timeout: 2_000 });
      } catch (error) {
        if (await backdrop.isVisible() && await backdrop.isEnabled()) throw error;
      }
    }
    await expect(backdrop).toBeHidden();
  }
}

/**
 * Launcher entries that still open (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B). They are reached from the tab strip's
 * "+" menu, because every open surface is a page and pages have no MENU key.
 */
const OPEN_LAUNCHER_ENTRIES: Record<string, string> = {
  Equation: 'New Equation tab',
  'New Equation': 'New Equation tab',
  'New Integration': 'New Integration',
};

export async function openLauncherApp(page: Page, categoryLabel: string, appLabel: string) {
  await closeSidePanelIfOpen(page);
  const tabMenuItem = OPEN_LAUNCHER_ENTRIES[appLabel];
  if (tabMenuItem && !(await page.getByTestId('keypad-menu').isVisible())) {
    await page.getByTestId('workspace-tab-add-menu').click();
    await page.getByTestId('workspace-tab-create-menu').getByRole('menuitem', { name: tabMenuItem, exact: true }).click();
    return;
  }
  await page.getByTestId('keypad-menu').click();
  await clickVisibleLauncherEntryByTitle(page, categoryLabel);
  await clickVisibleLauncherEntryByTitle(page, appLabel);
}

function exactText(label: string) {
  return new RegExp(`^${label.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}$`, 'i');
}

async function clickVisibleLauncherEntryByTitle(page: Page, label: string) {
  await page.locator('button.launcher-entry:visible')
    .filter({ has: page.locator('strong', { hasText: exactText(label) }) })
    .click();
}

/** Opens a singleton page (Settings, History, Guide, …) from the tab strip's "+" menu, which every surface has. */
export async function openPageFromTabMenu(page: Page, item: string) {
  await page.getByTestId('workspace-tab-add-menu').click();
  await page.getByTestId('workspace-tab-create-menu').getByRole('menuitem', { name: item, exact: true }).click();
}

/** Sets the output style on the Settings page, then returns to the tab that was active. */
export async function applySettingsOnSettingsPage(
  page: Page,
  settings: { outputStyle: 'exact' | 'decimal' | 'both' },
) {
  const returnKind = await page.locator('.workspace-tab.is-active').getAttribute('data-workspace-kind');
  await openPageFromTabMenu(page, 'Open Settings Page');
  const settingsPage = page.getByTestId('settings-page');
  await settingsPage.getByTestId('settings-category-general').click();
  await settingsPage.getByTestId('settings-active-category')
    .getByRole('button', { name: settings.outputStyle.toUpperCase(), exact: true }).first().click();
  await expect(settingsPage.getByTestId('settings-impact-output')).toContainText(settings.outputStyle.toUpperCase());
  await page.locator(`.workspace-tab[data-workspace-kind="${returnKind}"]`).first().getByRole('tab').click();
}

const uiScaleBaseViewports = new WeakMap<Page, { width: number; height: number }>();

/**
 * UI scale is the webview's (or browser's) native zoom (GRAPHING-UI1): at a scale the page gets 1/scale as many CSS
 * pixels. This emulates that on the window size the test set before its first call.
 */
export async function emulateUiScale(page: Page, scale: number, window?: { width: number; height: number }) {
  const base = window ?? uiScaleBaseViewports.get(page) ?? page.viewportSize() ?? { width: 1440, height: 1000 };
  uiScaleBaseViewports.set(page, base);
  await page.setViewportSize({ width: Math.round(base.width / scale), height: Math.round(base.height / scale) });
}
