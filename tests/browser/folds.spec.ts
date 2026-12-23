// Section folds (B-261127-folio-folds-and-contents), on fixtures/folds: five folds on the Guide tab (sections 2, 3 and
// 5 start closed), a contents list, collapse/expand all, "show all tabs" and "print this tab". The markup is open;
// the script closes the folds that start closed. The shared checks of overview.spec.ts (axe, 320 px, tabs keyboard,
// print) also run on this fixture; here the closed and the all-open state each get their own axe and reflow run.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const FILE = join(resolve(__dirname, '../../fixtures'), 'folds', 'overview.html');
const AXE_TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'];

function url(...hash: string[]): string {
  return pathToFileURL(FILE).href + (hash.length ? '#' + hash.join(',') : '');
}

const folds = (page: Page) => page.locator('#pan-guide details.fold:visible');
const fold = (page: Page, n: number) => page.locator(`#sec-${n}-en`);

async function openStates(page: Page): Promise<boolean[]> {
  return page.locator('#pan-guide [data-l="en"] details.fold').evaluateAll((ds) => ds.map((d) => (d as HTMLDetailsElement).open));
}

test('five folds, the ones marked closed are closed once the script runs, and the markup is open', async ({ page, browser }) => {
  await page.goto(url('en'));
  await expect(folds(page)).toHaveCount(5);
  expect(await openStates(page)).toEqual([true, false, false, true, false]);
  const context = await browser.newContext({ javaScriptEnabled: false });
  const bare = await context.newPage();
  await bare.goto(url());
  await expect(bare.locator('#pan-guide [data-l="en"] details.fold[open]')).toHaveCount(5);
  // the script's buttons are not there without script
  await expect(bare.locator('.foldbar').first()).toBeHidden();
  await expect(bare.locator('.tabtools')).toBeHidden();
  await context.close();
});

test('a hash to a closed fold opens it, and so does a contents link', async ({ page }) => {
  await page.goto(url('en', 'sec-2-en'));
  await expect(fold(page, 2)).toHaveJSProperty('open', true);
  await expect(fold(page, 3)).toHaveJSProperty('open', false);
  await page.goto(url('en'));
  await page.reload();
  await expect(fold(page, 5)).toHaveJSProperty('open', false);
  await page.locator('#pan-guide [data-l="en"] nav.contents a[href="#sec-5-en"]').click();
  await expect(fold(page, 5)).toHaveJSProperty('open', true);
  await expect(fold(page, 5)).toBeInViewport();
  await expect(page.locator('#pan-guide [data-l="en"] nav.contents li')).toHaveCount(5);
});

test('keyboard on a summary toggles the fold and keeps its id in the hash', async ({ page }) => {
  await page.goto(url('en'));
  const summary = fold(page, 2).locator('summary');
  await summary.focus();
  await page.keyboard.press('Enter');
  await expect(fold(page, 2)).toHaveJSProperty('open', true);
  await expect.poll(() => page.evaluate(() => location.hash)).toBe('#sec-2-en');
  await page.keyboard.press('Space');
  await expect(fold(page, 2)).toHaveJSProperty('open', false);
  await expect.poll(() => page.evaluate(() => location.hash)).toBe('#sec-2-en');
});

test('collapse all and expand all act on the tab in view', async ({ page }) => {
  await page.goto(url('en'));
  await page.getByRole('button', { name: 'Expand all' }).click();
  expect(await openStates(page)).toEqual([true, true, true, true, true]);
  await page.getByRole('button', { name: 'Collapse all' }).click();
  expect(await openStates(page)).toEqual([false, false, false, false, false]);
  await page.locator('#tab-notes').click();
  await expect(page.locator('#sec-6-en')).toHaveJSProperty('open', true);
  await page.getByRole('button', { name: 'Collapse all' }).click();
  await expect(page.locator('#sec-6-en')).toHaveJSProperty('open', false);
  expect(await openStates(page)).toEqual([false, false, false, false, false]);
});

test('print opens every fold and puts each back; print this tab prints one panel', async ({ page }) => {
  await page.goto(url('en'));
  const before = await openStates(page);
  await page.evaluate(() => window.dispatchEvent(new Event('beforeprint')));
  expect(await openStates(page)).toEqual([true, true, true, true, true]);
  await page.evaluate(() => window.dispatchEvent(new Event('afterprint')));
  expect(await openStates(page)).toEqual(before);

  await page.evaluate(() => {
    (window as unknown as { print: () => void }).print = () => {
      (window as unknown as { printedWith: string }).printedWith = document.documentElement.className;
    };
  });
  await page.getByRole('button', { name: 'Print this tab' }).click();
  expect(await page.evaluate(() => (window as unknown as { printedWith: string }).printedWith)).toContain('print-one');
  await page.emulateMedia({ media: 'print' });
  await expect(page.locator('#pan-guide')).toBeVisible();
  await expect(page.locator('#pan-notes')).toBeHidden();
  await page.evaluate(() => window.dispatchEvent(new Event('afterprint')));
  await expect(page.locator('html')).not.toHaveClass(/print-one/);
  await expect(page.locator('#pan-notes')).toBeVisible();
});

test('show all tabs shows every panel and toggles back', async ({ page }) => {
  await page.goto(url('en'));
  await expect(page.locator('#pan-notes')).toBeHidden();
  const button = page.getByRole('button', { name: 'Show all tabs' });
  await button.click();
  await expect(button).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('#pan-guide')).toBeVisible();
  await expect(page.locator('#pan-notes')).toBeVisible();
  await button.click();
  await expect(page.locator('#pan-notes')).toBeHidden();
});

for (const state of ['folded', 'all open'] as const) {
  test(`axe and 320 px reflow, ${state}, every language`, async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 640 });
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const found: string[] = [];
    for (const lang of ['en', 'uk']) {
      await page.goto(url(lang, 'guide'));
      await page.reload();
      if (state === 'all open') {
        await page.evaluate(() => document.querySelectorAll('details.fold').forEach((d) => ((d as HTMLDetailsElement).open = true)));
      }
      const axe = await new AxeBuilder({ page }).withTags(AXE_TAGS).analyze();
      for (const v of axe.violations) found.push(`${lang}: axe ${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join('; ')}`);
      const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
      if (wide > 0) found.push(`${lang}: page is ${wide}px wider than the viewport`);
    }
    expect(found).toEqual([]);
    expect(errors).toEqual([]);
  });
}
