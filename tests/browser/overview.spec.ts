// Browser checks of every committed fixture page (B-261124-folio-s6-browser-ci):
// reflow at 320 CSS px per language, theme and tab (WCAG 2.2 1.4.10), axe with zero violations, the tabs keyboard
// pattern, print shows every panel, and no console errors. Pages open from file://, nothing is fetched.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { readdirSync, existsSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const FIXTURES = resolve(__dirname, '../../fixtures');
const THEMES = ['light', 'dark'] as const;
const AXE_TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'];

const pages = readdirSync(FIXTURES)
  .map((name) => ({ name, file: join(FIXTURES, name, 'overview.html') }))
  .filter((p) => existsSync(p.file))
  .sort((a, b) => a.name.localeCompare(b.name));

function url(file: string, ...hash: string[]): string {
  return pathToFileURL(file).href + (hash.length ? '#' + hash.join(',') : '');
}

const errorsOf = new WeakMap<Page, string[]>();

/** Opens the page and records console errors and uncaught exceptions from then on (`consoleErrors`). */
async function open(page: Page, href: string): Promise<void> {
  const errors: string[] = [];
  errorsOf.set(page, errors);
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text());
  });
  page.on('pageerror', (e) => errors.push(e.message));
  await page.goto(href);
}

function consoleErrors(page: Page): string[] {
  return errorsOf.get(page) ?? [];
}

async function langs(page: Page): Promise<string[]> {
  return page.locator('[data-setlang]').evaluateAll((bs) => bs.map((b) => b.getAttribute('data-setlang') ?? ''));
}

async function tabs(page: Page): Promise<string[]> {
  return page.locator('[role="tab"]').evaluateAll((ts) => ts.map((t) => t.id.replace(/^tab-/, '')));
}

/** Elements whose box crosses the right edge of the viewport, plus the document's own overflow. */
async function overflow(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const width = document.documentElement.clientWidth;
    const out: string[] = [];
    if (document.documentElement.scrollWidth > width) {
      out.push(`document scrollWidth ${document.documentElement.scrollWidth} > ${width}`);
    }
    // Content that scrolls or is clipped inside a box narrower than the viewport is allowed by 1.4.10
    // (a wide table in its own scroller).
    const contained = (el: Element): boolean => {
      for (let a = el.parentElement; a && a !== document.body; a = a.parentElement) {
        if (['auto', 'scroll', 'hidden', 'clip'].includes(getComputedStyle(a).overflowX)) {
          return a.getBoundingClientRect().right <= width + 1;
        }
      }
      return false;
    };
    // An element overflows when its box, or content spilling out of a non-scrolling box (text in a chip with
    // min-width:0), reaches past the right edge.
    const offenders: Element[] = [];
    for (const el of Array.from(document.body.querySelectorAll('*'))) {
      const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) continue;
      if (contained(el)) continue;
      const spill = getComputedStyle(el).overflowX === 'visible' ? r.left + el.scrollWidth : r.right;
      if (Math.max(r.right, spill) > width + 1) offenders.push(el);
    }
    // Name the innermost ones: an ancestor of an offender overflows because of it.
    for (const el of offenders.filter((o) => !offenders.some((p) => p !== o && o.contains(p)))) {
      const cls = typeof el.className === 'string' && el.className ? '.' + el.className.split(/\s+/).join('.') : '';
      const r = el.getBoundingClientRect();
      out.push(`${el.tagName.toLowerCase()}${el.id ? '#' + el.id : ''}${cls} right=${Math.round(r.left + el.scrollWidth)}`);
    }
    return out.slice(0, 10);
  });
}

for (const fx of pages) {
  test.describe(fx.name, () => {
    for (const theme of THEMES) {
      test(`reflow at 320 px and axe, every language and tab, ${theme}`, async ({ page }) => {
        await page.setViewportSize({ width: 320, height: 640 });
        await open(page, url(fx.file, theme));
        const found: string[] = [];
        for (const lang of await langs(page)) {
          for (const tab of await tabs(page)) {
            await page.goto(url(fx.file, lang, theme, tab));
            await page.reload();
            await expect(page.locator('html')).toHaveAttribute('lang', lang);
            await expect(page.locator(`#pan-${tab}`)).toBeVisible();
            for (const o of await overflow(page)) found.push(`${lang}/${tab}: ${o}`);
            const axe = await new AxeBuilder({ page }).withTags(AXE_TAGS).analyze();
            for (const v of axe.violations) {
              found.push(`${lang}/${tab}: axe ${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(' ')).join('; ')}`);
            }
          }
        }
        expect(found, 'overflow at 320 px or axe violations').toEqual([]);
        expect(consoleErrors(page)).toEqual([]);
      });
    }

    test('tabs keyboard pattern', async ({ page }) => {
      await open(page, url(fx.file));
      const ids = await tabs(page);
      const first = page.locator(`#tab-${ids[0]}`);
      await first.focus();
      await expect(first).toHaveAttribute('aria-selected', 'true');
      for (let i = 1; i <= ids.length; i++) {
        await page.keyboard.press('ArrowRight');
        const id = ids[i % ids.length];
        await expect(page.locator(`#tab-${id}`)).toBeFocused();
        await expect(page.locator(`#tab-${id}`)).toHaveAttribute('aria-selected', 'true');
        await expect(page.locator(`#tab-${id}`)).toHaveAttribute('tabindex', '0');
        await expect(page.locator(`#pan-${id}`)).toBeVisible();
      }
      await page.keyboard.press('End');
      await expect(page.locator(`#tab-${ids[ids.length - 1]}`)).toBeFocused();
      await page.keyboard.press('Home');
      await expect(first).toBeFocused();
      await page.keyboard.press('ArrowLeft');
      await expect(page.locator(`#tab-${ids[ids.length - 1]}`)).toBeFocused();
      // Only the selected tab is in the Tab order.
      const inOrder = await page.locator('[role="tab"][tabindex="0"]').count();
      expect(inOrder).toBe(1);
      expect(consoleErrors(page)).toEqual([]);
    });

    test('page search finds text in a hidden tab, jumps to it, keyboard works', async ({ page }) => {
      await open(page, url(fx.file));
      if ((await page.locator('#q').count()) === 0) {
        // Search is opt-in (`search: true`): without it there is no box and no key handler.
        await page.keyboard.press('/');
        expect(consoleErrors(page)).toEqual([]);
        return;
      }
      const ids = await tabs(page);
      const last = ids[ids.length - 1];
      // A word that exists only in the last tab's panel body (a marker, so the test does not depend on the content).
      await page.evaluate((id) => {
        document.getElementById('pan-' + id)!.insertAdjacentHTML('beforeend', '<p id="zz-find">Zqxwv marker text</p>');
      }, last);
      await expect(page.locator('#q')).toBeVisible();
      await page.keyboard.press('/');
      await expect(page.locator('#q')).toBeFocused();
      await page.keyboard.type('zqxwv');
      await expect(page.locator('#hits li')).toHaveCount(1);
      await page.keyboard.press('ArrowDown');
      await expect(page.locator('#hits li[aria-selected="true"]')).toHaveCount(1);
      await page.keyboard.press('Enter');
      await expect(page.locator('#zz-find')).toBeVisible();
      await expect(page.locator('#zz-find')).toBeInViewport();
      await expect(page.locator('#hits')).toBeHidden();
      // No match shows the status line; Escape clears.
      await page.keyboard.press('/');
      await page.keyboard.type('qqqqqq-none');
      await expect(page.locator('#nohits')).toBeVisible();
      await page.keyboard.press('Escape');
      await expect(page.locator('#nohits')).toBeHidden();
      expect(consoleErrors(page)).toEqual([]);
    });

    test('a hash with any id opens its tab and scrolls to it', async ({ page }) => {
      await open(page, url(fx.file));
      // The fixtures have no ids inside panels, so put a marker low in the last one.
      const pan = await page.evaluate(() => {
        const last = Array.from(document.querySelectorAll('[role="tabpanel"]')).pop()!;
        last.insertAdjacentHTML('beforeend', '<div style="height:3000px"></div><p id="zz-deep">deep</p>');
        return last.id;
      });
      // A one-tab page (fixtures/minimal) has no other tab to start on: its only panel is always shown.
      if ((await tabs(page)).length > 1) await expect(page.locator(`#${pan}`)).toBeHidden();
      // A link inside the page (a hash change) opens the tab and scrolls to the id.
      await page.evaluate(() => (location.hash = 'zz-deep'));
      await expect(page.locator(`#${pan}`)).toBeVisible();
      await expect(page.locator('#zz-deep')).toBeInViewport();
      expect(consoleErrors(page)).toEqual([]);
    });

    test('print shows every panel', async ({ page }) => {
      await open(page, url(fx.file));
      await page.emulateMedia({ media: 'print' });
      for (const id of await tabs(page)) {
        await expect(page.locator(`#pan-${id}`)).toBeVisible();
      }
      await expect(page.locator('[role="tablist"]')).toBeHidden();
      expect(consoleErrors(page)).toEqual([]);
    });
  });
}

// The reflow check must catch a real regression: a pill chip that cannot wrap is wider than 320 px.
test('reflow check fails on a pill chip that overflows at 320 px', async ({ page }) => {
  const fx = pages.find((p) => p.name === 'mentalang');
  if (!fx) throw new Error('fixtures/mentalang/overview.html is missing');
  await page.setViewportSize({ width: 320, height: 640 });
  await open(page, url(fx.file));
  // Before the bad chip: the real page reflows.
  expect(await overflow(page)).toEqual([]);
  await page.addStyleTag({ content: '.chip{white-space:nowrap;max-width:none;flex-wrap:nowrap;overflow-wrap:normal}' });
  const panel = await page.evaluate(() => {
    // A chip in the shown language: the other languages' copies are display:none.
    const lang = document.documentElement.lang;
    const chip = Array.from(document.querySelectorAll('[role="tabpanel"] .chip:not(.warn)')).find((c) => {
      const l = c.closest('[data-l]');
      return !l || l.getAttribute('data-l') === lang;
    });
    if (!chip) throw new Error(`no chip in language ${lang}`);
    chip.textContent = 'A pill chip with a long label that cannot wrap at three hundred and twenty pixels';
    return chip.closest('[role="tabpanel"]')?.id.replace(/^pan-/, '') ?? '';
  });
  await page.locator(`#tab-${panel}`).click();
  const found = await overflow(page);
  expect(found.some((o) => o.includes('.chip')), found.join('\n')).toBe(true);
});
