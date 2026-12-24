// Site mode (fixtures/site/public): served over HTTP, so the page's own CSP (style-src 'self', script-src 'self') is
// the one in force. No console error or CSP violation; every command block gets a copy button; with scripts off all
// sections show and the commands stay selectable text.
import { expect, test } from '@playwright/test';
import { createServer, type Server } from 'node:http';
import { readFile } from 'node:fs/promises';
import type { AddressInfo } from 'node:net';
import { extname, join, resolve, sep } from 'node:path';

const ROOT = resolve(join(__dirname, '../../fixtures/site/public'));
const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml',
};

let server: Server;
let base = '';

test.beforeAll(async () => {
  server = createServer((req, res) => {
    // the 404 page links under the site's base path, so that prefix is served from the root too
    const url = decodeURIComponent((req.url ?? '').split(/[?#]/)[0]).replace(/^\/folio-site\//, '/');
    const path = resolve(join(ROOT, url === '/' ? 'index.html' : url));
    if (!path.startsWith(ROOT + sep)) {
      res.writeHead(403).end();
      return;
    }
    readFile(path).then(
      (body) => res.writeHead(200, { 'content-type': TYPES[extname(path)] ?? 'application/octet-stream' }).end(body),
      async () => res.writeHead(404, { 'content-type': TYPES['.html'] }).end(await readFile(join(ROOT, '404.html'))),
    );
  });
  await new Promise<void>((ok) => server.listen(0, '127.0.0.1', ok));
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
});
test.afterAll(() => {
  server.close();
});

test('no console error and no CSP violation over HTTP', async ({ page }) => {
  const problems: string[] = [];
  page.on('console', (m) => {
    if (m.type() === 'error' || /content security policy/i.test(m.text())) problems.push(m.text());
  });
  page.on('pageerror', (e) => problems.push(e.message));
  await page.addInitScript(() => {
    document.addEventListener('securitypolicyviolation', (e) => {
      console.error('CSP violation: ' + e.violatedDirective + ' ' + e.blockedURI);
    });
  });
  const bad: string[] = [];
  page.on('response', (r) => {
    if (r.status() >= 400) bad.push(`${r.status()} ${r.url()}`);
  });
  await page.goto(base);
  await page.waitForLoadState('networkidle');
  // the script ran: it removes the no-js class
  await expect(page.locator('html')).not.toHaveClass(/no-js/);
  expect(problems).toEqual([]);
  expect(bad).toEqual([]);
  // the 404 page loads its own files under the base path, with no CSP violation
  problems.length = 0;
  bad.length = 0;
  const missing = await page.goto(base + 'no-such-page.html');
  expect(missing?.status()).toBe(404);
  await page.waitForLoadState('networkidle');
  await expect(page.locator('h1')).toContainText('Page not found');
  expect(bad).toEqual([`404 ${base}no-such-page.html`]);
  // the browser logs the page's own 404 status as an error
  expect(problems.filter((p) => !p.includes('status of 404'))).toEqual([]);
});

test('every command block has a copy button that copies its text', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto(base);
  const blocks = page.locator('[role=tabpanel] pre');
  const count = await blocks.count();
  expect(count).toBeGreaterThan(0);
  const bars = page.locator('.cbar');
  // the bars sit in tabs that may be hidden; count them in the DOM
  expect(await bars.count()).toBe(count);
  for (const bar of await bars.all()) {
    await expect(bar.getByRole('button', { name: 'Copy' })).toHaveCount(1);
  }
  const first = blocks.first();
  const text = await first.evaluate((p) => p.textContent ?? '');
  await first.locator('xpath=preceding-sibling::div[contains(@class,"cbar")][1]').getByRole('button', { name: 'Copy' }).click();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(text);
});

test('with scripts off every section shows and commands are selectable', async ({ browser }) => {
  const context = await browser.newContext({ javaScriptEnabled: false });
  const page = await context.newPage();
  await page.goto(base);
  await expect(page.locator('html')).toHaveClass(/no-js/);
  const panels = page.locator('[role=tabpanel]');
  expect(await panels.count()).toBeGreaterThan(1);
  for (const panel of await panels.all()) await expect(panel).toBeVisible();
  const blocks = page.locator('pre');
  expect(await blocks.count()).toBeGreaterThan(0);
  for (const block of await blocks.all()) {
    await expect(block).toBeVisible();
    expect(await block.evaluate((p) => getComputedStyle(p).userSelect)).not.toBe('none');
  }
  await context.close();
});

test('headings link to themselves, the header has a breadcrumb and a share button', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  // without the system share sheet the button copies the address
  await page.addInitScript(() => Object.defineProperty(navigator, 'share', { value: undefined }));
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(base);
  await expect(page.locator('.crumb a')).toContainText('Example docs');
  await page.locator('#shareBtn').click();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(page.url());
  const panel = page.locator('[role=tabpanel]').first();
  await expect(panel.locator('h2 > a.anchor')).toHaveCount(1);
  const fold = panel.locator('details.fold').first();
  const id = await fold.getAttribute('id');
  // the link sits beside the fold, not inside its summary, and following it keeps the fold open
  await panel.locator(`a.anchor[href="#${id}"]`).first().click();
  await expect(fold).toHaveAttribute('open', '');
  expect(page.url()).toContain(`#${id}`);
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
});
