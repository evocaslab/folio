// The `diagram` block (fixtures/diagrams): Atlas's one page script lights paths, moves by arrow keys and plays a
// flow; without script and in print the whole picture shows; the colours follow the page's theme switch. Reflow at
// 320 px and axe run for this page in overview.spec.ts.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const FILE = pathToFileURL(resolve(join(__dirname, '../../fixtures/diagrams/overview.html'))).href;

const errors: string[] = [];
test.beforeEach(({ page }) => {
  errors.length = 0;
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text());
  });
  page.on('pageerror', (e) => errors.push(e.message));
});
test.afterEach(() => {
  expect(errors, 'console errors (a refused script shows here)').toEqual([]);
});

const picture = (page: Page, name: string): Locator => page.locator(`svg[data-atlas="${name}"]`);
const node = (page: Page, id: string): Locator => page.locator(`[id="${id}"]`);

/** The opacity of every box and line of a picture: all 1 when nothing is dimmed. */
const opacities = (svg: Locator): Promise<string[]> =>
  svg
    .locator('g.node, .atlas-node, g.edge, g.atlas-edge')
    .evaluateAll((els) => [...new Set(els.map((e) => getComputedStyle(e).opacity))]);

test('hover lights a path, a click pins it, and the pictures do not light each other', async ({ page }) => {
  await page.goto(FILE);
  const parts = picture(page, 'containers');
  await node(page, 'containers/api').hover();
  await expect(parts).toHaveClass(/atlas-dim/);
  await expect(node(page, 'containers/api')).toHaveClass(/atlas-on/);
  await expect(node(page, 'containers/db')).toHaveClass(/atlas-down/);
  await expect(picture(page, 'pickup')).not.toHaveClass(/atlas-dim/);
  await node(page, 'containers/app').click();
  await page.mouse.move(0, 0);
  await expect(parts).toHaveClass(/atlas-pinned/);
  await node(page, 'containers/app').click();
  await page.mouse.move(0, 0);
  await expect(parts).not.toHaveClass(/atlas-dim/);
});

test('arrow keys move between boxes and Escape clears', async ({ page }) => {
  await page.goto(`${FILE}#pickup`);
  const svg = picture(page, 'pickup');
  await node(page, 'pickup/api.start').focus();
  await expect(svg).toHaveClass(/atlas-dim/);
  await page.keyboard.press('ArrowRight'); // along the arrow out of the box
  await expect(node(page, 'pickup/api.check')).toBeFocused();
  await expect(node(page, 'pickup/api.check')).toHaveClass(/atlas-on/);
  await page.keyboard.press('Escape');
  await expect(svg).not.toHaveClass(/atlas-dim/);
});

test('a flow plays step by step', async ({ page }) => {
  await page.goto(`${FILE}#pickup`);
  const svg = picture(page, 'pickup');
  // Until asked for, the controls are one button: it opens the bar and starts playing.
  await expect(svg.locator('[data-ctl="next"]')).toHaveCount(0);
  await svg.locator('[data-ctl="main"]').click();
  await svg.locator('[data-ctl="reset"]').click();
  await svg.locator('[data-ctl="next"]').click();
  await expect(node(page, 'pickup/api.start')).toHaveClass(/atlas-on/);
  await svg.locator('[data-ctl="main"]').click();
  await expect(node(page, 'pickup/api.end')).toHaveClass(/atlas-(on|seen)/, { timeout: 15_000 });
});

const link = (page: Page): Locator => page.locator('p a[href="#containers/api"]:visible');

test('a text link pins its box and lights the path, also when followed twice', async ({ page }) => {
  await page.goto(FILE);
  for (let i = 0; i < 2; i++) {
    await link(page).click();
    await page.mouse.move(0, 0);
    await expect(picture(page, 'containers')).toHaveClass(/atlas-pinned/);
    await expect(node(page, 'containers/api')).toHaveClass(/atlas-sel/);
  }
});

test('a link to a box in the address pins it on load', async ({ page }) => {
  await page.goto(`${FILE}#containers/api`);
  await expect(node(page, 'containers/api')).toHaveClass(/atlas-sel/);
});

test("a box's tooltip lists the sections that link to it", async ({ page }) => {
  await page.goto(FILE);
  await expect(node(page, 'containers/api').locator('> title')).toHaveText(
    'Locker service · Mentioned in: Who talks to what',
  );
  await expect(node(page, 'containers/db').locator('> title')).toHaveText('Parcel store');
});

for (const javaScriptEnabled of [true, false]) {
  test(`a box with an inside view is a link to that picture, script ${javaScriptEnabled ? 'on' : 'off'}`, async ({
    browser,
  }) => {
    const context = await browser.newContext({ javaScriptEnabled });
    const page = await context.newPage();
    await page.goto(FILE);
    await expect(node(page, 'containers/api')).toHaveAttribute('href', '#diagram-pickup');
    await node(page, 'containers/api').click();
    await expect(page).toHaveURL(/#diagram-pickup$/);
    await expect(picture(page, 'pickup')).toBeInViewport();
    await context.close();
  });
}

test('the page search finds a box by its label and pins it', async ({ page }) => {
  await page.goto(FILE);
  await page.locator('#q').fill('parcel store');
  await page.locator('#hits li').first().click();
  await page.mouse.move(0, 0);
  await expect(node(page, 'containers/db')).toHaveClass(/atlas-sel/);
});

test('without script the whole picture shows and there is no control bar', async ({ browser }) => {
  const context = await browser.newContext({ javaScriptEnabled: false });
  const page = await context.newPage();
  await page.goto(FILE);
  for (const name of ['containers', 'pickup']) {
    await expect(picture(page, name)).toBeVisible();
    expect(await opacities(picture(page, name))).toEqual(['1']);
  }
  await expect(page.locator('.atlas-bar')).toHaveCount(0);
  await context.close();
});

test('print shows both pictures whole, in light colours, without the control bar', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'dark' });
  await page.goto(FILE);
  await node(page, 'containers/app').click();
  await page.evaluate(() => window.dispatchEvent(new Event('beforeprint')));
  await page.emulateMedia({ media: 'print', colorScheme: 'dark' });
  for (const name of ['containers', 'pickup']) {
    await expect(picture(page, name)).toBeVisible();
    // Polled: the click above dims with a 0.18 s fade, which may still be running when the media changes.
    await expect.poll(() => opacities(picture(page, name))).toEqual(['1']);
    await expect(picture(page, name).locator(':scope > rect').first()).toHaveCSS('fill', 'rgb(255, 255, 255)');
  }
  await expect(page.locator('.atlas-bar').first()).toBeHidden();
});

for (const [system, chosen, dark] of [
  ['light', 'light', false],
  ['dark', 'dark', true],
  ['light', 'dark', true],
  ['dark', 'light', false],
] as const) {
  test(`the pictures follow the theme switch: system ${system}, chosen ${chosen}`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: system });
    await page.goto(`${FILE}#${chosen}`);
    await expect(page.locator('html')).toHaveAttribute('data-theme', chosen);
    const fill = dark ? 'rgb(15, 20, 26)' : 'rgb(255, 255, 255)';
    for (const name of ['containers', 'pickup']) {
      await expect(page.locator(`svg[data-atlas="${name}"] > rect`).first()).toHaveCSS('fill', fill);
    }
  });
}

for (const theme of ['light', 'dark'] as const) {
  test(`strong contrast draws the pictures' lines in the ink, ${theme}`, async ({ page }) => {
    await page.goto(`${FILE}#${theme}`);
    const colours = () =>
      picture(page, 'containers').evaluate((svg) => {
        const css = getComputedStyle(svg);
        return [css.getPropertyValue('--atlas-line').trim(), css.getPropertyValue('--ink').trim()];
      });
    const [line, ink] = await colours();
    expect(line).not.toBe(ink);
    await page.locator('.look > summary').click();
    await page.getByRole('radio', { name: 'Strong' }).check();
    await expect(page.locator('html')).toHaveAttribute('data-contrast', 'strong');
    expect(await colours()).toEqual([ink, ink]);
  });
}
