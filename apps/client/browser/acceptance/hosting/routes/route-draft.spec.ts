import type { Locator, Page } from '@playwright/test';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json' with { type: 'json' };
import { onOperations } from '../../../gallery/steps';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });
const deviceId = 'device-atlas';
const applicationId = 'app-vaultwarden';
const destination = 'https://archive.example.test/Guides/Getting-Started?from=mail';
const app = 'mail-relay-with-a-long-name-for-the-picker';
const conflict = 'That name is reserved.';

function gate() {
  let resolve!: () => void;
  const promise = new Promise<void>(done => { resolve = done; });
  return { promise, resolve };
}

async function fixture(page: Page, hosted: boolean) {
  const writes: unknown[] = [];
  let reads = 0;
  const loading = gate();
  const sending = gate();
  const atlas = { id: deviceId, name: 'atlas', ssh: { enabled: true } };
  const list = hosted ? [{ ...inventory.routes[0], deviceId }] : [];
  await page.addInitScript(({ hosted, origin }) => {
    if (hosted) localStorage.setItem('anima.hostedHub', origin);
  }, { hosted, origin: HUB_ORIGIN });
  await onOperations(page, ['ApplicationRoutes'], request => request.fulfill({ json: { data: {
    applicationRoutes: list, devices: { edges: [{ node: atlas }] },
  } } }));
  await onOperations(page, ['RouteMachines'], async request => {
    reads++;
    if (reads === 1) {
      await loading.promise;
      return request.fulfill({ json: { errors: [{ message: 'Inventory unavailable.', extensions: { code: 'CONFLICT' } }] } });
    }
    const edges = [atlas, { ...atlas, id: 'nas', name: 'offline-nas' }].map(node => ({ node }));
    return request.fulfill({ json: { data: { devices: { edges } } } });
  });
  await onOperations(page, ['Containers'], request => {
    if ((request.request().postDataJSON() as { variables: { deviceId: string } }).variables.deviceId !== deviceId) {
      return request.fulfill({ json: { errors: [{ message: 'Offline', extensions: { code: 'CONFLICT' } }] } });
    }
    const ports = ['0.0.0.0:993->443/tcp'];
    if (reads > 2) ports.push('0.0.0.0:1194->80/udp');
    const containers = [{ id: '1'.repeat(64), name: 'mail', managedApplicationId: applicationId, composeProject: app, ports }];
    return request.fulfill({ json: { data: { containers } } });
  });
  await onOperations(page, ['AddApplicationRoute'], async request => {
    writes.push((request.request().postDataJSON() as { variables: unknown }).variables);
    await sending.promise;
    return request.fulfill({ json: { errors: [{ message: conflict, extensions: { code: 'CONFLICT' } }] } });
  });
  return { writes, loading, sending };
}

async function capture(target: Locator, label: string) {
  await target.evaluate(el => el.scrollIntoView({ block: 'center' }));
  await target.page().screenshot({ path: test.info().outputPath(label + '.png'), scale: 'css', animations: 'disabled' });
  expect(await target.evaluate(el => el.scrollWidth <= el.clientWidth && el.getBoundingClientRect().right <= innerWidth)).toBe(true);
}

async function tapSubmit(submit: Locator) {
  await capture(submit, 'actions');
  expect(await submit.evaluate(el => {
    const { x, top, bottom, width, height } = el.getBoundingClientRect();
    return height >= 44 && [top + 2, bottom - 2].every(y => el.contains(document.elementFromPoint(x + width / 2, y)));
  })).toBe(true);
  await submit.tap();
}

async function openForm(page: Page, hosted: boolean) {
  const state = await fixture(page, hosted);
  await page.goto('/hosting/routes');
  const open = page.getByRole('button', { name: 'Add a route', exact: true });
  if (!hosted) await expect(page.getByText('No routes yet')).toBeVisible();
  await open.click();
  await expect(page.getByRole('status', { name: /Reading the applications/ })).toBeVisible();
  state.loading.resolve();
  await expect(page.getByText('Inventory unavailable.')).toBeVisible();
  await page.getByRole('button', { name: 'Try again' }).click();
  await expect(page.getByText('Not read now: offline-nas.')).toBeVisible();
  if (hosted) await expect(page.getByRole('radio', { name: 'TCP stream' })).toHaveCount(0);
  else {
    await page.getByRole('radio', { name: 'UDP stream' }).click();
    await expect(page.getByText(/No application that Anima installed/)).toBeVisible();
    await page.getByRole('button', { name: 'Cancel', exact: true }).click();
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await open.click();
  }
  return state;
}

async function chooseApplication(page: Page): Promise<Locator> {
  const choice = page.getByRole('combobox', { name: 'Application', exact: true });
  const line = await choice.locator('option').filter({ hasText: app }).textContent();
  await choice.selectOption({ label: line ?? '' });
  return choice;
}

for (const [width, kind] of [[320, 'UDP stream'], [390, 'Redirect'], [1280, 'TCP stream']] as const) {
  const udp = kind === 'UDP stream';
  const transport = udp ? 'UDP_STREAM' : 'TCP_STREAM';
  const port = udp ? 1194 : 993;
  test.describe('H110 at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: width < 768 });
    test('recover targets, review ' + kind + ' and edit after a refusal', async ({ page }) => {
      const hosted = kind === 'Redirect';
      const { writes, sending } = await openForm(page, hosted);

      const protocol = udp ? 'openvpn' : 'imaps';
      const selected = page.getByRole('radio', { name: kind, exact: true });
      await selected.click();
      const target = await chooseApplication(page);
      await capture(target, 'target');
      const name = 'mail.example.test';
      await page.getByLabel('Name', { exact: true }).fill(name);
      if (hosted) await page.getByLabel('Redirect to', { exact: true }).fill(destination);
      else {
        await page.getByLabel('Port of the hub', { exact: true }).fill('9993');
        await page.getByRole('radio', { name: 'Public', exact: true }).click();
        await page.getByLabel('Protocol', { exact: true }).selectOption(protocol);
      }
      const review = page.getByRole('button', { name: 'Review route' });
      await review.click();
      const panel = page.getByRole('region', { name: /^Review / });
      await expect(panel.getByRole('heading')).toBeFocused();
      for (const text of hosted ? [destination] : [protocol, '9993', udp ? '1194' : '993']) {
        await expect(panel.getByText(text, { exact: true })).toBeVisible();
      }
      if (udp) await expect(panel).toContainText('UDP requires a direct network path');
      await capture(panel, 'review');
      expect(writes).toEqual([]);
      const submit = page.getByRole('button', { name: 'Add route', exact: true });
      if (width < 768) await tapSubmit(submit);
      else await submit.press('Enter');
      await expect(submit).toHaveAttribute('aria-busy', 'true');
      await page.keyboard.press('Escape');
      await expect(page.getByRole('dialog', { name: 'Add a route' })).toBeVisible();
      sending.resolve();
      await expect(page.getByText(conflict)).toBeVisible();
      await page.getByRole('button', { name: 'Back to edit' }).click();
      await expect(selected).toBeFocused();
      await expect(target.locator('option:checked')).toContainText(app);
      await expect(page.getByLabel('Name', { exact: true })).toHaveValue(name);
      await page.getByRole('button', { name: 'Cancel', exact: true }).click();
      await expect(page.getByRole('dialog')).toHaveCount(0);
      expect(writes).toEqual([{ input: { deviceId, applicationId, name, access: hosted ? 'PRIVATE' : 'PUBLIC',
        kind: hosted ? 'REDIRECT' : transport, listenPort: hosted ? null : 9993,
        port: hosted ? null : port, protocol: hosted ? null : protocol, redirectTo: hosted ? destination : null } }]);
    });
  });
}

test('H21: Web route locks the draft until the hub answers and restores editing on refusal', async ({ page, watch }) => {
  const { writes, sending } = await openForm(page, false);
  const target = await chooseApplication(page);
  const name = page.getByLabel('Name', { exact: true });
  const submit = page.getByRole('button', { name: 'Add route', exact: true });
  const cancel = page.getByRole('button', { name: 'Cancel', exact: true });
  const controls = [cancel, target, name,
    page.getByRole('radio', { name: 'Redirect', exact: true }), page.getByRole('radio', { name: 'Public', exact: true })];
  await name.fill('wiki.example.test');
  await submit.press('Enter');
  try {
    await expect(submit).toHaveAttribute('aria-busy', 'true');
    await expect(submit).toBeFocused();
    for (const control of controls) await expect(control).toBeDisabled();
    await page.keyboard.press('Enter');
    await expect.poll(() => writes.length).toBe(1);
    await capture(submit, 'web-pending');
  } finally {
    sending.resolve();
  }
  await expect(page.getByText(conflict)).toBeVisible();
  for (const control of controls) await expect(control).toBeEnabled();
  await expect(target.locator('option:checked')).toContainText(app);
  await expect(name).toHaveValue('wiki.example.test');
  await name.fill('another.example.test');
  await cancel.press('Enter');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  expect(writes).toEqual([{ input: { deviceId, applicationId, name: 'wiki.example.test', access: 'PRIVATE',
    kind: 'WEB', listenPort: null, port: 993, protocol: null, redirectTo: null } }]);
  expect(watch.pageErrors).toEqual([]);
});
