import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 1000 } });

function region(parent: Locator | Page, name: string) {
  return parent.getByRole('region', { name, exact: true });
}

function button(parent: Locator, name: string) {
  return parent.getByRole('button', { name, exact: true });
}

async function capture(target: Page | Locator, name: string) {
  await target.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function centre(target: Locator) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(target).toBeInViewport({ ratio: 1 });
}

async function typography(page: Page) {
  const type = region(page, 'Type');
  const size = (target: Locator) => target.evaluate(node => parseFloat(getComputedStyle(node).fontSize));
  const body = type.getByText('Status of machines, cloud devices and servers, in one view.');
  const label = type.getByText('Download for macOS');
  const display = type.getByText('Every machine you own');
  await expect(type.locator('dt')).toHaveCount(7);
  expect(await size(display)).toBeGreaterThan(await size(body));
  expect(await size(body)).toBeGreaterThan(await size(label));
  await expect(type.getByText('ssh ops@atlas.lan', { exact: false })).toHaveCSS('font-family', /mono/i);

  const colour = region(page, 'Colour');
  const colours: string[] = [];
  for (const role of ['up', 'degraded', 'down', 'warning']) {
    const row = colour.getByRole('listitem').filter({ hasText: 'status-' + role });
    const chip = row.locator('.chip');
    await expect(chip).toBeVisible();
    colours.push(await chip.evaluate(node => getComputedStyle(node).backgroundColor));
  }
  expect(new Set(colours).size).toBe(4);
  for (const background of colours) expect(background).not.toMatch(/,\s*0\)$/);

  // Keep both captures viewport-sized and separate from the computed-style reads.
  await centre(type);
  await capture(page, 'type');
  await centre(colour);
  await capture(page, 'colour');
}

async function marks(page: Page) {
  const icons = region(page, 'Icons · Carbon and brand marks');
  const rows = icons.getByRole('listitem');
  for (const name of ['SSH', 'VNC, Live sessions', 'RDP', 'macOS', 'Anima OS']) {
    const icon = rows.filter({ hasText: name }).locator('svg');
    await expect(icon).toBeVisible();
    await expect(icon).toHaveAttribute('aria-hidden', 'true');
    expect(await icon.evaluate(node => {
      const bounds = (node as SVGSVGElement).getBBox();
      return bounds.width > 0 && bounds.height > 0;
    })).toBe(true);
  }
  const corners = page.getByRole('region', { name: /^Corners ·/ });
  for (const [token, radius] of [['sm', '2'], ['md', '4'], ['lg', '4']] as const) {
    await expect(corners.getByRole('img', { name: 'radius-' + token + ', ' + radius + ' px' })).toHaveCSS('border-radius', radius + 'px');
  }
  const search = page.getByPlaceholder('Search by name', { exact: true });
  await search.fill('atlas');
  await expect(search).toHaveAccessibleName('Search devices');
  await page.getByRole('button', { name: 'Replay the entrance' }).click();
  await expect(search).toHaveValue('atlas');
  await centre(search);
  await expect(icons).toBeInViewport({ ratio: 1 });
  await expect(corners).toBeInViewport({ ratio: 1 });
  await capture(page, 'marks-and-controls');
}

async function deviceLanguage(page: Page) {
  const lane = region(page, 'Language');
  const choices = button(lane, 'More ways to connect to nas');
  await centre(choices);
  await choices.press('ArrowDown');
  await expect(lane.getByRole('menuitem', { name: /^SSH/ })).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await expect(lane.getByRole('menuitem', { name: /^VNC/ })).toBeFocused();
  await capture(page, 'connect-menu');
  await page.keyboard.press('Enter');
  await expect(lane.getByRole('menu')).toBeHidden();
  await expect(lane.getByText('Disk 91% full on /srv. Chosen: VNC.')).toBeVisible();
  const tabs = lane.getByRole('tablist', { name: 'Device tabs' });
  const overview = tabs.getByRole('tab', { name: 'Overview' });
  const checks = tabs.getByRole('tab', { name: /^Checks/ });
  await overview.press('ArrowRight');
  await expect(checks).toBeFocused();
  await expect(overview).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('Enter');
  await expect(checks).toHaveAttribute('aria-selected', 'true');
  const identity = region(lane, 'Identity');
  await expect(identity.locator('dt')).toHaveText(['Host', 'IP address', 'Operating system', 'Last seen']);
  await expect(identity.locator('dd')).toHaveText(['nas.home.arpa', '192.168.178.42', 'Debian 13 (trixie)', '2 minutes ago']);
  const down = lane.getByRole('list', { name: 'Devices that need a look' });
  await expect(down.getByRole('link', { name: /backup-01/ })).toHaveAttribute('href', '/devices');
  await expect(down.getByRole('listitem')).toHaveAttribute('data-edge', 'down');
  const up = lane.getByRole('list', { name: 'Devices that are up' });
  await expect(up.getByRole('link')).toHaveCount(2);
  await expect(up.getByRole('link', { name: /pop-os/ })).toContainText('100%');
  // Firefox can crop the bottom row when the screenshot itself moves the viewport.
  await centre(identity);
  await capture(page, 'identity');
  await centre(region(lane, 'Devices'));
  await expect(up.getByRole('link', { name: /pop-os/ })).toBeInViewport({ ratio: 1 });
  await capture(page, 'availability');
}

async function controls(page: Page) {
  const lane = region(region(page, 'Components'), 'Controls');
  const buttons = region(lane, 'Buttons');
  await expect(button(buttons, 'Primary disabled')).toBeDisabled();
  await expect(button(buttons, 'Busy')).toBeDisabled();
  await expect(button(buttons, 'Busy')).toHaveAttribute('aria-busy', 'true');
  await expect(button(buttons, 'Saving')).toHaveAttribute('aria-busy', 'true');
  // These are border-box buttons. Compare used widths and painted pixels before
  // viewport coordinates introduce position-dependent floating-point differences.
  const feedback = buttons.getByRole('button', { name: /^(Save|Saving|Saved)$/ });
  await expect(feedback).toHaveCount(3);
  const widths = [];
  for (const name of ['Save', 'Saving', 'Saved']) {
    const target = button(buttons, name);
    await expect(target).toBeVisible();
    widths.push(await target.evaluate(node => {
      const style = getComputedStyle(node);
      return { width: style.width, box: style.boxSizing, rect: node.getBoundingClientRect().width * window.devicePixelRatio };
    }));
  }
  expect(new Set(widths.map(({ rect }) => Math.round(rect))).size, JSON.stringify(widths)).toBe(1);
  const [first] = widths;
  if (!first) throw new Error('Missing Save button');
  const expected = { box: 'border-box', width: first.width };
  expect(widths.map(({ box, width }) => ({ box, width })), JSON.stringify(widths)).toEqual([expected, expected, expected]);
  await capture(buttons, 'button-states');

  const segmented = region(lane, 'Segmented control');
  const status = segmented.getByRole('radiogroup', { name: 'Status', exact: true });
  const small = segmented.getByRole('radiogroup', { name: 'Status, small' });
  await centre(segmented);
  await status.getByRole('radio', { name: /^All/ }).press('End');
  await expect(status.getByRole('radio', { name: /^Offline/ })).toBeFocused();
  await expect(small.getByRole('radio', { name: /^Offline/ })).toBeChecked();
  const macWebKit = test.info().project.name === 'webkit' && process.platform === 'darwin';
  await page.keyboard.press(macWebKit ? 'Alt+Tab' : 'Tab');
  await expect(segmented.getByRole('radio', { name: 'Grid' })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(segmented.getByRole('radio', { name: 'Table' })).toBeChecked();
  await expect(segmented.getByRole('radio', { name: 'Table' })).toHaveCSS('outline-style', 'solid');
  await expect(segmented.getByText('Chosen: down, table.')).toBeVisible();
  await capture(segmented, 'keyboard-selection');
}

async function fields(page: Page) {
  const inputs = region(page, 'Inputs');
  await expect(inputs.getByRole('textbox', { name: 'Disabled' })).toBeDisabled();
  await expect(inputs.getByRole('combobox', { name: 'Select, invalid' })).toHaveAttribute('aria-invalid', 'true');
  const host = inputs.getByRole('textbox', { name: 'Host' });
  const protocol = inputs.getByRole('combobox', { name: 'Protocol' });
  await host.fill('nas.lan');
  await protocol.selectOption({ label: 'RDP' });
  await expect(protocol).toHaveValue('RDP');
  await expect(host).toHaveValue('nas.lan');
  const heights = await Promise.all([host, protocol, button(inputs, 'Test connection')].map(control =>
    control.evaluate(node => node.getBoundingClientRect().height)));
  expect(new Set(heights).size).toBe(1);
  await capture(inputs, 'inputs');

  const field = region(page, 'Field');
  const port = field.getByRole('spinbutton', { name: 'Port' });
  await expect(port).toHaveValue('70000');
  await expect(port).toHaveAttribute('aria-invalid', 'true');
  await expect(port).toHaveAccessibleDescription('Use a number from 1 to 65535.');
  const key = field.getByRole('textbox', { name: 'Fingerprint' });
  await expect(key).toHaveAttribute('aria-invalid', 'true');
  await expect(key).toHaveAccessibleDescription('This does not match the saved key.');
  await expect(field.getByRole('spinbutton', { name: 'Timeout' })).toHaveAccessibleDescription('Seconds, 1 to 300.');
  await capture(field, 'validation');
}

async function guidance(page: Page) {
  const tips = region(page, 'HelpTip');
  const trigger = button(tips, 'About placement');
  await centre(trigger);
  await button(tips, 'About allowed ports').focus();
  const macWebKit = test.info().project.name === 'webkit' && process.platform === 'darwin';
  await page.keyboard.press(macWebKit ? 'Alt+Tab' : 'Tab');
  await expect(trigger).toBeFocused();
  await page.keyboard.press('Enter');
  const panel = tips.getByRole('status');
  await expect(button(tips, 'About allowed ports')).toHaveAttribute('aria-expanded', 'false');
  await expect(panel).toHaveCount(1);
  await expect(panel).toHaveText('This panel is wider than the room to the right, so it moves left.');
  await expect(panel).toBeInViewport({ ratio: 1 });
  await expect(trigger).toHaveAttribute('aria-controls', await panel.evaluate(node => node.id));
  await panel.hover();
  await expect(trigger).toHaveAttribute('aria-expanded', 'true');
  await expect(trigger).toHaveCSS('outline-style', 'solid');
  await capture(page, 'edge-help');
  await page.keyboard.press('Escape');
  await expect(panel).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect(trigger).toHaveAttribute('aria-expanded', 'false');
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const theme of ['dark', 'light'] as const) {
    test.describe('Shared specimen in ' + theme, () => {
      test.beforeEach(async ({ page }) => {
        await page.emulateMedia({ colorScheme: theme });
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/specimen');
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await expect(page.getByRole('heading', { name: 'Specimen', exact: true })).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
      });

      test.afterEach(async ({ page, watch, hub }) => {
        expect(new URL(page.url()).pathname).toBe('/specimen');
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });

      test('DS-01: separate type and status colour roles', async ({ page }) => { await typography(page); });
      test('DS-01: draw remote and platform marks and retain search across replay', async ({ page }) => { await marks(page); });
      test('DS-06: choose a connection and inspect device identity and grouped rows', async ({ page }) => { await deviceLanguage(page); });
      test('DS-04: reserve feedback width and synchronize keyboard choices', async ({ page }) => { await controls(page); });
      test('DS-04: align connection inputs and associate inline and stacked errors', async ({ page }) => { await fields(page); });
      test('DS-05: pin edge guidance and return focus on Escape', async ({ page }) => { await guidance(page); });
    });
  }
}
