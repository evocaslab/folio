// Browser checks of every committed fixture page (B-261124-folio-s6-browser-ci):
// reflow at 320 CSS px per language, theme and tab (WCAG 2.2 1.4.10), axe with zero violations, the tabs keyboard
// pattern, print shows every panel, and no console errors. Pages open from file://, nothing is fetched.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { readdirSync, existsSync, readFileSync } from 'node:fs';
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

test('composite: the level switch shows one level, is remembered, and follows a link', async ({ page }) => {
  const file = join(FIXTURES, 'composite', 'overview.html');
  await open(page, url(file, 'en'));
  const plain = page.locator('[data-l="en"] [data-lv="plain"]');
  const scientific = page.locator('[data-l="en"] [data-lv="scientific"]');
  await expect(plain).toBeVisible();
  await expect(scientific).toBeHidden();
  await page.locator('[data-setlevel="scientific"]').click();
  await expect(scientific).toBeVisible();
  await expect(plain).toBeHidden();
  await page.reload();
  await expect(scientific).toBeVisible();
  await page.goto(url(file, 'en', 'level-plain'));
  await page.reload();
  await expect(plain).toBeVisible();
  expect(consoleErrors(page)).toEqual([]);
});

test('the policy applies the hashed styles and style attributes, and refuses an added style element', async ({ page }) => {
  await open(page, url(join(FIXTURES, 'charts', 'overview.html'), 'en'));
  // the kit's chart script writes `style="fill:…"`: a dropped attribute would leave the bars black
  const bar = page.locator('ui-chart rect[data-series]').first();
  await expect(bar).toBeAttached();
  expect(await bar.evaluate((e) => getComputedStyle(e).fill)).not.toBe('rgb(0, 0, 0)');
  expect(consoleErrors(page)).toEqual([]);
  const outline = await page.evaluate(() => {
    const added = document.createElement('style');
    added.textContent = 'body { outline: 3px solid red }';
    document.head.append(added);
    return getComputedStyle(document.body).outlineStyle;
  });
  expect(outline).toBe('none');
  await expect.poll(() => consoleErrors(page).join()).toContain('Content Security Policy');
});

test('composite without script shows both levels and no switch', async ({ browser }) => {
  const context = await browser.newContext({ javaScriptEnabled: false });
  const page = await context.newPage();
  await page.goto(url(join(FIXTURES, 'composite', 'overview.html')));
  await expect(page.locator('.levels')).toBeHidden();
  for (const level of ['plain', 'scientific']) {
    await expect(page.locator(`[data-l="en"] [data-lv="${level}"]`)).toBeVisible();
  }
  await context.close();
});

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
      // Up and Down stay with the page: a horizontal tab list does not take them.
      for (const key of ['ArrowUp', 'ArrowDown']) {
        await page.keyboard.press(key);
        await expect(page.locator(`#tab-${ids[ids.length - 1]}`)).toHaveAttribute('aria-selected', 'true');
      }
      // A hidden panel is one the browser's find in page can open: its match event selects the tab.
      if (ids.length > 1) {
        await expect(page.locator(`#pan-${ids[0]}`)).toHaveAttribute('hidden', 'until-found');
        await page.locator(`#pan-${ids[0]}`).dispatchEvent('beforematch');
        await expect(first).toHaveAttribute('aria-selected', 'true');
        await expect(page.locator(`#pan-${ids[0]}`)).toBeVisible();
        await first.focus();
        await page.keyboard.press('ArrowLeft');
      }
      // Only the selected tab is in the Tab order.
      const inOrder = await page.locator('[role="tab"][tabindex="0"]').count();
      expect(inOrder).toBe(1);
      expect(consoleErrors(page)).toEqual([]);
    });

    test('page search finds text in a hidden tab, jumps to it, keyboard works', async ({ page }) => {
      await open(page, url(fx.file));
      if (!/^search:\s*true\b/m.test(readFileSync(join(FIXTURES, fx.name, 'overview.yaml'), 'utf8'))) {
        // Search is opt-in (`search: true`): without it there is no box and no key handler.
        await expect(page.locator('#q')).toHaveCount(0);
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

// Filter and sort (`{.filter .sort}` in composite, `features: {filter: true}` in the fixture with feature cards).
test.describe('filter and sort', () => {
  const file = (name: string): string => join(FIXTURES, name, 'overview.html');
  const withCards = pages.find((p) => readFileSync(p.file, 'utf8').includes('<ul class="cards features">'))?.name ?? '';
  /** The marked table and list of the language on screen. */
  const table = (page: Page) => page.locator('[data-filter]:visible', { has: page.locator('table') });
  const list = (page: Page) => page.locator('[data-filter]:visible', { has: page.locator('ul:not(.cards)') });
  const rows = (page: Page) => table(page).locator('tbody tr:visible');
  const limits = (page: Page) => table(page).locator('tbody tr td:nth-child(4)');

  test('text box and facet chips filter rows and announce the count', async ({ page }) => {
    await open(page, url(file('composite'), 'en'));
    const box = table(page).getByRole('searchbox', { name: 'Filter' });
    const status = table(page).getByRole('status');
    await expect(rows(page)).toHaveCount(6);
    await box.fill('NETWORK address');
    await expect(rows(page)).toHaveCount(1);
    await expect(status).toHaveText('1 / 6');
    await box.fill('qqqqqq-none');
    await expect(rows(page)).toHaveCount(0);
    await expect(status).toHaveText('No matches');
    await box.press('Escape');
    await expect(rows(page)).toHaveCount(6);
    await expect(status).toHaveText('');
    // Facets only for columns with few values that repeat.
    await expect(table(page).getByRole('group')).toHaveCount(2);
    const low = table(page).getByRole('group', { name: 'Severity' }).getByRole('button', { name: 'Low' });
    await low.focus();
    await page.keyboard.press('Space');
    await expect(low).toHaveAttribute('aria-pressed', 'true');
    await expect(rows(page)).toHaveCount(2);
    await table(page).getByRole('group', { name: 'Family' }).getByRole('button', { name: 'brand' }).click();
    await expect(rows(page)).toHaveCount(1);
    await low.click();
    await expect(rows(page)).toHaveCount(2);
    expect(consoleErrors(page)).toEqual([]);
  });

  test('headers sort by keyboard with aria-sort, numbers in number order; a list has a sort button', async ({ page }) => {
    await open(page, url(file('composite'), 'en'));
    const head = table(page).getByRole('columnheader', { name: 'Limit' });
    const original = ['9', '10', '1', '400', '25', '4'];
    await expect(head).toHaveAttribute('aria-sort', 'none');
    await expect(limits(page)).toHaveText(original);
    await head.getByRole('button').focus();
    await page.keyboard.press('Enter');
    await expect(head).toHaveAttribute('aria-sort', 'ascending');
    await expect(limits(page)).toHaveText(['1', '4', '9', '10', '25', '400']);
    await page.keyboard.press('Enter');
    await expect(head).toHaveAttribute('aria-sort', 'descending');
    await expect(limits(page)).toHaveText(['400', '25', '10', '9', '4', '1']);
    await page.keyboard.press('Enter');
    await expect(head).toHaveAttribute('aria-sort', 'none');
    await expect(limits(page)).toHaveText(original);
    const items = list(page).locator('li');
    const sort = list(page).getByRole('button', { name: /^Sort/ });
    await sort.click();
    await expect(sort).toHaveText('Sort: A–Z');
    await expect(items).toHaveText(['Needs no network', 'Prints in full', 'Works from a file']);
    await sort.click();
    await expect(items).toHaveText(['Works from a file', 'Prints in full', 'Needs no network']);
    await sort.click();
    await expect(sort).toHaveText('Sort');
    await expect(items).toHaveText(['Works from a file', 'Prints in full', 'Needs no network']);
    expect(consoleErrors(page)).toEqual([]);
  });

  test('controls follow the language and reach a table that carries the attributes itself', async ({ page }) => {
    await open(page, url(file('composite'), 'en'));
    // What a fragment may do: the attributes on the table, no wrapper.
    await page.evaluate(() => {
      document
        .getElementById('pan-overview')!
        .insertAdjacentHTML('beforeend', '<table id="zz-own" data-sort><thead><tr><th>N</th></tr></thead><tbody><tr><td>2</td></tr><tr><td>1</td></tr></tbody></table>');
    });
    await page.locator('[data-setlang="uk"]').click();
    await expect(table(page).getByRole('searchbox', { name: 'Фільтр' })).toBeVisible();
    await expect(table(page).getByRole('group', { name: 'Серйозність' })).toBeVisible();
    await page.locator('#zz-own th button').click();
    await expect(page.locator('#zz-own td')).toHaveText(['1', '2']);
    await page.locator('[data-setlang="en"]').click();
    // Made again, not added twice: a table and a list in each of two languages; the rebuild restores the order.
    await expect(page.locator('#pan-overview .fbar')).toHaveCount(4);
    await expect(page.locator('#zz-own th button')).toHaveCount(1);
    await expect(page.locator('#zz-own td')).toHaveText(['2', '1']);
    expect(consoleErrors(page)).toEqual([]);
  });

  test('a link into a filtered-out row clears the filter', async ({ page }) => {
    await open(page, url(file('composite'), 'en'));
    await rows(page).first().evaluate((r) => (r.id = 'zz-row'));
    await table(page).getByRole('searchbox').fill('qqqqqq-none');
    await expect(page.locator('#zz-row')).toBeHidden();
    await page.evaluate(() => (location.hash = 'zz-row'));
    await expect(page.locator('#zz-row')).toBeVisible();
    await expect(table(page).getByRole('searchbox')).toHaveValue('');
    expect(consoleErrors(page)).toEqual([]);
  });

  test('the features data block filters its cards', async ({ page }) => {
    await open(page, url(file(withCards), 'en'));
    const block = page.locator('[data-filter]:visible', { has: page.locator('ul.features') }).first();
    const cards = block.locator('li.card:visible');
    const all = await cards.count();
    const name = (await cards.first().locator('b').textContent()) ?? '';
    await block.getByRole('searchbox', { name: 'Filter' }).fill(name);
    await expect(cards.first()).toContainText(name);
    expect(await cards.count()).toBeLessThan(all);
    expect(consoleErrors(page)).toEqual([]);
  });

  test('print shows the rows a filter hides, without the controls', async ({ page }) => {
    await open(page, url(file('composite'), 'en'));
    await table(page).getByRole('searchbox').fill('network');
    await expect(rows(page)).toHaveCount(1);
    await page.emulateMedia({ media: 'print' });
    await expect(page.locator('#pan-overview [data-l="en"] tbody tr:visible')).toHaveCount(6);
    await expect(page.locator('.fbar:visible')).toHaveCount(0);
  });

  for (const theme of THEMES) {
    test(`at 320 px the controls work, nothing overflows and axe is clean, ${theme}`, async ({ page }) => {
      await page.setViewportSize({ width: 320, height: 640 });
      await open(page, url(file('composite'), 'en', theme));
      await table(page).getByRole('columnheader', { name: 'Limit' }).getByRole('button').click();
      await table(page).getByRole('button', { name: 'Low' }).click();
      await list(page).getByRole('button', { name: /^Sort/ }).click();
      await expect(limits(page).locator('visible=true')).toHaveText(['25', '400']);
      expect(await overflow(page)).toEqual([]);
      const axe = await new AxeBuilder({ page }).withTags(AXE_TAGS).analyze();
      expect(axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join('; ')}`)).toEqual([]);
      expect(consoleErrors(page)).toEqual([]);
    });
  }

  test.describe('script off', () => {
    test.use({ javaScriptEnabled: false });
    for (const theme of THEMES) {
      test(`the plain tables and lists, no controls, ${theme}`, async ({ page }) => {
        await page.setViewportSize({ width: 320, height: 640 });
        await page.emulateMedia({ colorScheme: theme });
        await open(page, url(file('composite')));
        const english = page.locator('#pan-overview [data-l="en"]');
        await expect(english.locator('tbody tr:visible')).toHaveCount(6);
        await expect(english.locator('[data-filter] li:visible')).toHaveCount(3);
        await expect(page.locator('.fbar, .sortb, [aria-sort]')).toHaveCount(0);
        await expect(page.locator('#pan-overview')).not.toContainText('{.filter');
        expect(await overflow(page)).toEqual([]);
      });
    }
  });
});

// The shared kit's parts (B-261205-folio-ui-parity-and-version-mark): the theme choice and the About panel.
test.describe('theme choice and About', () => {
  const file = join(FIXTURES, 'composite', 'overview.html');
  const theme = (page: Page, value: string) => page.locator('ui-theme-switch label', { has: page.locator(`[value="${value}"]`) });
  const root = (page: Page) => page.locator('html');

  test('the choice sets the theme, survives a reload and follows the language', async ({ page }) => {
    await open(page, url(file, 'en'));
    await expect(root(page)).toHaveAttribute('data-theme', 'light');
    await theme(page, 'dark').click();
    await expect(root(page)).toHaveAttribute('data-theme', 'dark');
    await page.reload();
    await expect(page.locator('ui-theme-switch [value="dark"]')).toBeChecked();
    await expect(root(page)).toHaveAttribute('data-theme', 'dark');
    // "system" follows the browser.
    await theme(page, 'system').click();
    await expect(root(page)).toHaveAttribute('data-theme', 'light');
    await page.emulateMedia({ colorScheme: 'dark' });
    await expect(root(page)).toHaveAttribute('data-theme', 'dark');
    await page.locator('[data-setlang="uk"]').click();
    await expect(page.getByRole('radio', { name: 'Темна', exact: true })).toBeVisible();
    expect(consoleErrors(page)).toEqual([]);
  });

  test('a theme in the link wins without being stored', async ({ page }) => {
    await open(page, url(file, 'en', 'dark'));
    await expect(root(page)).toHaveAttribute('data-theme', 'dark');
    await page.goto(url(file, 'en'));
    await page.reload();
    await expect(root(page)).toHaveAttribute('data-theme', 'light');
    expect(consoleErrors(page)).toEqual([]);
  });

  test('About shows the version mark and copies the diagnostics', async ({ page, context }) => {
    await context.grantPermissions(['clipboard-read', 'clipboard-write']).catch(() => undefined);
    await open(page, url(file, 'en'));
    const mark = JSON.parse((await page.locator('#folio-page').textContent()) ?? '') as Record<string, string>;
    expect(mark.schema).toBe('folio.page/1');
    await page.locator('ui-about button[data-open]').click();
    const dialog = page.getByRole('dialog');
    await expect(dialog).toBeVisible();
    for (const want of [`folio: ${mark.folio}`, `ui: ${mark.ui}`, mark.commit!, 'language: en', 'theme: system']) {
      await expect(dialog.locator('pre')).toContainText(want);
    }
    await dialog.locator('ui-copy button').click();
    await expect(dialog.locator('ui-copy')).toHaveAttribute('data-state', 'copied');
    expect(await page.evaluate(() => navigator.clipboard.readText())).toContain(`ui: ${mark.ui}`);
    await dialog.locator('form button').click();
    await expect(dialog).toBeHidden();
    expect(consoleErrors(page)).toEqual([]);
  });

  test('print uses the light theme and then restores the choice', async ({ page }) => {
    await open(page, url(file, 'en', 'dark'));
    await page.evaluate(() => window.dispatchEvent(new Event('beforeprint')));
    await expect(root(page)).toHaveAttribute('data-theme', 'light');
    await page.evaluate(() => window.dispatchEvent(new Event('afterprint')));
    await expect(root(page)).toHaveAttribute('data-theme', 'dark');
    expect(consoleErrors(page)).toEqual([]);
  });

  for (const th of THEMES) {
    test(`the open About panel at 320 px: nothing overflows and axe is clean, ${th}`, async ({ page }) => {
      await page.setViewportSize({ width: 320, height: 640 });
      await open(page, url(file, 'uk', th));
      await page.locator('ui-about button[data-open]').click();
      await expect(page.getByRole('dialog')).toBeVisible();
      expect(await overflow(page)).toEqual([]);
      const axe = await new AxeBuilder({ page }).withTags(AXE_TAGS).analyze();
      expect(axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join('; ')}`)).toEqual([]);
      expect(consoleErrors(page)).toEqual([]);
    });
  }

  test('strong contrast, font size and reduced motion apply, survive a reload, and reset forgets them', async ({ page }) => {
    await open(page, url(file, 'en'));
    await page.locator('.look > summary').click();
    await page.getByRole('radio', { name: 'Strong' }).check();
    await page.getByRole('combobox', { name: 'Font size' }).selectOption('1.5');
    await page.getByRole('checkbox', { name: 'Reduce motion' }).check();
    await theme(page, 'dark').click();
    await page.reload();
    await expect(root(page)).toHaveAttribute('data-contrast', 'strong');
    await expect(root(page)).toHaveAttribute('data-motion', 'reduce');
    await expect(root(page)).toHaveAttribute('data-theme', 'dark');
    expect(await page.evaluate(() => getComputedStyle(document.body).fontSize)).toBe('24px');
    const token = (name: string) => page.evaluate((n) => getComputedStyle(document.documentElement).getPropertyValue(n).trim(), name);
    expect(await token('--muted')).toBe(await token('--ink'));
    await page.locator('.look > summary').click();
    await page.getByRole('button', { name: 'Reset' }).click();
    await expect(root(page)).toHaveAttribute('data-contrast', 'default');
    await expect(root(page)).not.toHaveAttribute('data-motion', 'reduce');
    await expect(root(page)).toHaveAttribute('data-theme', 'light');
    await expect(page.locator('ui-theme-switch [value="system"]')).toBeChecked();
    expect(consoleErrors(page)).toEqual([]);
  });

  test('an appearance choice keeps the theme of the link', async ({ page }) => {
    await open(page, url(file, 'en', 'dark'));
    await page.locator('.look > summary').click();
    await page.getByRole('radio', { name: 'Strong' }).check();
    await expect(root(page)).toHaveAttribute('data-theme', 'dark');
    expect(consoleErrors(page)).toEqual([]);
  });

  for (const th of THEMES) {
    test(`the open appearance fold at 320 px: nothing overflows and axe is clean, ${th}`, async ({ page }) => {
      await page.setViewportSize({ width: 320, height: 640 });
      await open(page, url(file, 'uk', th));
      await page.locator('.look > summary').click();
      await expect(page.locator('ui-appearance')).toBeVisible();
      expect(await overflow(page)).toEqual([]);
      const axe = await new AxeBuilder({ page }).withTags(AXE_TAGS).analyze();
      expect(axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join('; ')}`)).toEqual([]);
      expect(consoleErrors(page)).toEqual([]);
    });
  }

  test.describe('script off', () => {
    test.use({ javaScriptEnabled: false });
    for (const th of THEMES) {
      test(`no theme choice, About is plain text, nothing overflows, ${th}`, async ({ page }) => {
        await page.setViewportSize({ width: 320, height: 640 });
        await page.emulateMedia({ colorScheme: th });
        await open(page, url(file));
        await expect(page.locator('.look')).toBeHidden();
        await expect(page.locator('ui-theme-switch')).toBeHidden();
        await expect(page.locator('ui-about pre')).toBeVisible();
        await expect(page.locator('ui-about pre')).toContainText('ui: v');
        await expect(page.locator('ui-about ui-copy')).toBeHidden();
        expect(await overflow(page)).toEqual([]);
      });
    }
  });
});

// The `chart` block (B-261205-folio-chart-blocks): every kind with and without script, both themes, 320 px, print.
// fixtures/charts has the three charts of a bench page (reference scatter, grouped bars, lines) on the first tab and
// a bar, a plain scatter and a time series on the second.
test.describe('charts', () => {
  const file = join(FIXTURES, 'charts', 'overview.html');
  const kinds = {
    bench: ['True against false positive rate', 'Findings per class', 'Recall over versions'],
    kinds: ['Orders per weekday', 'Time against input size', 'Queue length over time'],
  };
  /** The chart with this title, in the language on screen. */
  const figure = (page: Page, title: string) =>
    page.locator('[data-chart] figure:visible', { has: page.locator('figcaption b', { hasText: title }) });
  const clean = async (page: Page) => {
    expect(await overflow(page)).toEqual([]);
    const axe = await new AxeBuilder({ page }).withTags(AXE_TAGS).analyze();
    expect(axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join('; ')}`)).toEqual([]);
  };

  for (const theme of THEMES) {
    test(`script on: drawing, folded table, clean at 320 px, ${theme}`, async ({ page }) => {
      await page.setViewportSize({ width: 320, height: 640 });
      await open(page, url(file, 'en', theme));
      for (const [tab, titles] of Object.entries(kinds)) {
        await page.locator(`#tab-${tab}`).click();
        for (const title of titles) {
          const chart = figure(page, title);
          // The kit puts its redrawn SVG inside its own wrappers.
          await expect(chart.locator('[data-ui-chart-plot] svg[role="img"]:visible')).toHaveCount(1);
          await expect(chart.locator('table')).toBeHidden();
          await chart.locator('summary').click();
          await expect(chart.locator('table')).toBeVisible();
        }
        // Every chart the kit draws is enhanced; the one with a reference line stays the build's drawing.
        await expect(page.locator(`#pan-${tab} ui-chart[data-ready]:visible`)).toHaveCount(tab === 'bench' ? 2 : 3);
        await clean(page);
      }
      await page.locator('#tab-bench').click();
      await expect(figure(page, kinds.bench[0]!).locator('.ui-chart-reference')).toHaveCount(1);
      expect(consoleErrors(page)).toEqual([]);
    });
  }

  test('script on: the kit shows the values of a mark from the keyboard', async ({ page }) => {
    await open(page, url(file, 'en'));
    await page.locator('#tab-kinds').click();
    const chart = figure(page, 'Orders per weekday');
    // The kit draws when the tab gets a width.
    await expect(chart.locator('[data-ui-chart-plot] svg[role="img"]:visible')).toHaveCount(1);
    await chart.locator('.ui-chart-area').focus();
    await page.keyboard.press('ArrowRight');
    await expect(chart.locator('.ui-chart-readout')).toContainText('21');
    expect(consoleErrors(page)).toEqual([]);
  });

  test('print shows each drawing and its table, also from a tab never opened', async ({ page }) => {
    await open(page, url(file, 'en'));
    await page.evaluate(() => window.dispatchEvent(new Event('beforeprint')));
    await page.emulateMedia({ media: 'print' });
    for (const title of [...kinds.bench, ...kinds.kinds]) {
      const chart = figure(page, title);
      await expect(chart.locator('svg.ui-chart-svg:visible')).toHaveCount(1);
      await expect(chart.locator('table')).toBeVisible();
    }
    expect(consoleErrors(page)).toEqual([]);
  });

  for (const theme of THEMES) {
    // axe cannot run with JavaScript disabled: load the page without its scripts instead (the data blocks stay).
    test(`without the page's scripts axe is clean at 320 px, ${theme}`, async ({ page }) => {
      await page.setViewportSize({ width: 320, height: 640 });
      await page.emulateMedia({ colorScheme: theme });
      // The page writes its own scripts as a bare `<script>` tag; a type the browser does not run switches them off.
      const bare = readFileSync(file, 'utf8').replaceAll('<script>', '<script type="text/plain">');
      await page.setContent(bare);
      await expect(page.locator('ui-chart[data-ready]')).toHaveCount(0);
      await clean(page);
    });
  }

  test.describe('script off', () => {
    test.use({ javaScriptEnabled: false });
    for (const theme of THEMES) {
      test(`the drawing and the table are there, no overflow at 320 px, ${theme}`, async ({ page }) => {
        await page.setViewportSize({ width: 320, height: 640 });
        await page.emulateMedia({ colorScheme: theme });
        await open(page, url(file));
        for (const title of [...kinds.bench, ...kinds.kinds]) {
          const chart = figure(page, title);
          await expect(chart.locator('[data-ui-chart-plot] > svg[role="img"]')).toBeVisible();
          await chart.locator('summary').click();
          await expect(chart.locator('table')).toBeVisible();
        }
        expect(await overflow(page)).toEqual([]);
      });

      test(`print shows each drawing and its folded table, ${theme}`, async ({ page }) => {
        await page.emulateMedia({ media: 'print', colorScheme: theme });
        await open(page, url(file));
        for (const title of [...kinds.bench, ...kinds.kinds]) {
          const chart = figure(page, title);
          await expect(chart.locator('svg.ui-chart-svg:visible')).toHaveCount(1);
          await expect(chart.locator('table')).toBeVisible();
        }
      });
    }
  });
});

// The reflow check must catch a real regression: a pill chip that cannot wrap is wider than 320 px.
// Code blocks: a copy button and a wrap toggle on each `pre` (composite has a fenced block in both languages).
test.describe('code blocks', () => {
  test('copy puts the code on the clipboard; wrap toggles; controls follow the language', async ({ page, context }) => {
    await context.grantPermissions(['clipboard-read', 'clipboard-write']).catch(() => undefined);
    await open(page, url(join(FIXTURES, 'composite', 'overview.html'), 'en'));
    const pre = page.locator('pre:visible').first();
    const bar = page.locator('.cbar:visible').first();
    const copy = bar.getByRole('button', { name: 'Copy' });
    await copy.focus();
    await page.keyboard.press('Enter');
    await expect(bar.getByRole('button', { name: 'Copied' })).toBeVisible();
    expect(await page.evaluate(() => navigator.clipboard.readText())).toContain('folio build --check');
    const wrap = bar.getByRole('button', { name: 'Wrap lines' });
    await wrap.click();
    await expect(wrap).toHaveAttribute('aria-pressed', 'true');
    await expect(pre).toHaveAttribute('data-wrap', '');
    await page.locator('[data-setlang="uk"]').click();
    await expect(page.locator('.cbar:visible').first().getByRole('button', { name: 'Копіювати' })).toBeVisible();
    expect(consoleErrors(page)).toEqual([]);
  });
});

test('reflow check fails on a pill chip that overflows at 320 px', async ({ browser }) => {
  const fx = pages.find((p) => p.name === 'zorblat');
  if (!fx) throw new Error('fixtures/zorblat/overview.html is missing');
  // the test adds the bad style itself, which the page's policy refuses
  const context = await browser.newContext({ bypassCSP: true, colorScheme: 'light' });
  const page = await context.newPage();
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
  await context.close();
});
