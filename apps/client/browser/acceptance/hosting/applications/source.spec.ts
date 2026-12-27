import type { Locator, Page } from '@playwright/test';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { onOperations } from '../../../gallery/steps';
import { activityFixture } from '../../../gallery/hosting/applications/fixtures/activity';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const settled = '8bcc6f2eec84f4e9864cb3cb2ba57ecd23ee4817';
const saved = {
  applicationId: inventory.managed, repository: '0190a000-0000-7000-8005-000000000087',
  path: 'deploy/production/compose.yaml', branch: 'stable', commit: 'a'.repeat(40), follow: 'AUTO',
  pending: 'b'.repeat(40), held: 'NEW_VARIABLE', checkedAt: '2026-12-11T18:00:00Z', problem: 'The repository could not be read.',
};

async function machineFixture(page: Page) {
  await activityFixture(page);
  const machine = { ...inventory.readable, status: 'UP', metricsSource: 'DAEMON', readings: null,
    ssh: { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey' } } };
  await onOperations(page, ['HostingMachines'], route => {
    const devices = { edges: [{ node: machine }], pageInfo: { hasNextPage: false, endCursor: null } };
    return route.fulfill({ json: { data: { devices } } });
  });
  return machine;
}

async function evidence(page: Page) {
  const machine = await machineFixture(page);
  const calls: string[] = [];
  let resume!: () => void;
  const hold = new Promise<void>(resolve => { resume = resolve; });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: unknown };
    if (query.includes('query HostingRecordedApplicationSource')) {
      expect(variables).toEqual({ applicationId: inventory.managed });
      calls.push('saved');
      const count = calls.filter(name => name === 'saved').length;
      await hold;
      const applicationSource = count === 1 ? { ...saved, applicationId: inventory.denied.id } : count === 2 ? saved : null;
      return route.fulfill({ json: { data: { applicationSource } } });
    }
    if (query.includes('query HostingAppliedRepositorySource')) {
      expect(variables).toEqual({ applicationId: inventory.managed, deviceId: machine.id });
      calls.push('applied');
      const count = calls.filter(name => name === 'applied').length;
      await hold;
      if (count === 1) return route.fulfill({ json: { errors: [{ message: 'Proof unavailable.', extensions: { code: 'CONFLICT' } }] } });
      const applicationAppliedSource = count === 2 ? { commit: settled, settledAt: '2026-12-11T17:40:00Z' } : null;
      return route.fulfill({ json: { data: { applicationAppliedSource } } });
    }
    return route.fallback();
  });
  return { calls, resume };
}

async function capture(page: Page, control: Locator, file: string, phone: boolean) {
  await control.evaluate(node => node.scrollIntoView({ block: 'center', inline: 'nearest' }));
  await expect(control).toBeInViewport({ ratio: 1 });
  const bounds = await control.evaluate(node => {
    const rect = node.getBoundingClientRect();
    const x = rect.left + rect.width / 2;
    const clear = [rect.top + 1, rect.bottom - 1].every(y => node.contains(document.elementFromPoint(x, y)));
    return { clear, height: rect.height, fits: node.scrollWidth <= node.clientWidth, offset: window.scrollX };
  });
  expect(bounds).toMatchObject({ clear: true, fits: true, offset: 0 });
  if (phone) expect(bounds.height).toBeGreaterThanOrEqual(44);
  await page.screenshot({ path: test.info().outputPath(file + '.png'), animations: 'disabled', scale: 'css' });
}

async function verifyConfiguration(page: Page, activate: (button: Locator) => Promise<void>, phone: boolean) {
  const target = { applicationId: inventory.managed, deviceId: inventory.readable.id };
  const recorded = { version: saved.repository, recordedAt: saved.checkedAt,
    services: [{ service: 'web', restartPolicy: { mode: 'ALWAYS', failureLimit: null } }] };
  let reads = 0;
  let release!: () => void;
  const hold = new Promise<void>(resolve => { release = resolve; });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: unknown };
    if (!query.includes('query HostingApplicationConfiguration')) return route.fallback();
    expect(variables).toEqual(target);
    reads++;
    await hold;
    const managedApplicationConfig = reads > 2
      ? { ...target, state: reads === 3 ? 'RECONCILING' : 'UNAVAILABLE', recorded: null }
      : { ...target, deviceId: reads === 1 ? inventory.denied.id : target.deviceId, state: 'RECORDED', recorded };
    return route.fulfill({ json: { data: { managedApplicationConfig } } });
  });
  const panel = page.getByRole('region', { name: 'Recorded configuration' });
  await activate(panel.getByRole('button', { name: 'Read configuration', exact: true }));
  try {
    await expect(panel.getByRole('status')).toContainText('Reading recorded configuration');
    await expect(panel.getByRole('button')).toHaveAttribute('aria-disabled', 'true');
  } finally {
    release();
  }
  await expect(panel.getByRole('alert')).toContainText('could not verify');
  await expect(panel).not.toContainText(recorded.version);
  const retry = panel.getByRole('button', { name: 'Read configuration again' });
  await capture(page, retry, 'configuration-retry', phone);
  await activate(retry);
  await expect(panel).toContainText(recorded.version);
  await expect(panel.getByRole('region', { name: 'Container exit' })).toContainText('Always restart on exit');
  const health = panel.getByRole('region', { name: 'Health checks' });
  await expect(health).toContainText('A failed health check alone does not trigger a restart.');
  await expect(health).toContainText('15 minutes');
  // At double type size the two paragraphs together exceed the phone viewport.
  await capture(page, health.getByText(/^A failed health check/), 'health', false);
  await capture(page, health.getByText(/^The default downtime/), 'threshold', false);
  await expect(panel.getByRole('alert')).toHaveCount(0);
  await capture(page, panel.getByRole('button', { name: 'Compare a restart policy' }), 'recorded', phone);
  await activate(retry);
  await expect(panel.getByRole('status')).toContainText('being reconciled');
  await expect(panel).not.toContainText(recorded.version);
  await expect(panel.getByRole('button', { name: 'Compare a restart policy' })).toHaveCount(0);
  await activate(retry);
  await expect(panel.getByRole('status')).toContainText('no verified configuration');
  expect(reads).toBe(4);
}

for (const width of [1280, 320, 390]) {
  test.describe('H87 source recovery at ' + String(width) + 'px', () => {
    const phone = width < 768;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    lateProof(width, phone);
    test('recover applied evidence independently and discard stale proof on refresh', async ({ page, watch }) => {
      const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
      await page.addInitScript(size => {
        localStorage.setItem('anima.theme', size === 390 ? 'light' : 'dark');
        if (size === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, width);
      const { calls, resume } = await evidence(page);
      await page.goto('/hosting/machines/' + inventory.readable.id);
      const row = page.getByRole('button', { name: /mosaic/ });
      await expect(row).toBeVisible();
      await activate(row);
      const source = page.getByRole('region', { name: 'Repository source' });
      const proof = source.getByRole('region', { name: 'Applied repository evidence' });
      try {
        await expect(source.getByText('Reading the saved source…')).toBeVisible();
        await expect(proof.getByRole('status')).toContainText('Reading…');
      } finally {
        resume();
      }
      await expect(source.getByRole('alert')).toContainText('could not verify');
      await expect(proof.getByRole('status')).toContainText('could not read');
      await expect(source).not.toContainText(saved.commit);
      await page.evaluate(async enlarged => {
        if (enlarged) document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      }, width === 320);
      const retry = proof.getByRole('button', { name: 'Retry reading applied commit' });
      await capture(page, retry, 'failed', phone);
      await activate(retry);
      await expect(proof).toContainText(settled);
      await expect(proof).toContainText('Settled at');
      await expect(proof).toBeFocused();
      await capture(page, proof, 'settled', false);
      await expect(source.getByRole('alert')).toBeVisible();
      expect(calls.filter(name => name === 'saved')).toHaveLength(1);
      const refresh = source.getByRole('button', { name: 'Read source again' });
      await activate(refresh);
      await expect(source).toContainText(saved.commit);
      await expect(source).toContainText(saved.pending);
      await expect(proof).toContainText('Unavailable');
      await expect(proof.locator('code')).toHaveCount(0);
      await expect(source).not.toContainText(settled);
      await expect(source).toContainText('New environment variable reference');
      await expect(source).toContainText(saved.problem);
      await expect(source).toContainText(saved.branch);
      await capture(page, refresh, 'queue', phone);
      await activate(refresh);
      await expect(source).toContainText('No repository source is recorded');
      await expect(source).not.toContainText(saved.pending);
      await verifyConfiguration(page, activate, phone);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

async function heldQueue(page: Page) {
  const machine = await machineFixture(page);
  let release!: () => void;
  const delay = new Promise<void>(resolve => { release = resolve; });
  const reads = { saved: 0, applied: 0 };
  await onOperations(page, ['HostingRecordedApplicationSource'], route => {
    const request = route.request().postDataJSON() as { variables: unknown };
    expect(request.variables).toEqual({ applicationId: inventory.managed });
    const applicationSource = ++reads.saved === 1
      ? { ...saved, held: 'HISTORY_REWRITTEN', problem: null }
      : { ...saved, commit: saved.pending, pending: null, held: null, problem: null, checkedAt: '2026-12-11T18:02:00Z' };
    return route.fulfill({ json: { data: { applicationSource } } });
  });
  await onOperations(page, ['HostingAppliedRepositorySource'], async route => {
    const request = route.request().postDataJSON() as { variables: unknown };
    expect(request.variables).toEqual({ applicationId: inventory.managed, deviceId: machine.id });
    const first = ++reads.applied === 1;
    if (first) await delay;
    const applicationAppliedSource = first
      ? { commit: settled, settledAt: '2026-12-11T17:40:00Z' }
      : { commit: saved.commit, settledAt: '2026-12-11T18:01:00Z' };
    return route.fulfill({ json: { data: { applicationAppliedSource } } });
  });
  return { reads, release };
}

function lateProof(width: number, phone: boolean) {
  test('a delayed applied commit cannot replace newer evidence after a branch history hold clears', async ({ page, watch }) => {
    const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 390 ? 'light' : 'dark');
    const { reads, release } = await heldQueue(page);
    const source = page.getByRole('region', { name: 'Repository source' });
    const proof = source.getByRole('region', { name: 'Applied repository evidence' });
    const reason = source.getByText('Branch history changed', { exact: true });
    const refresh = source.getByRole('button', { name: 'Read source again' });
    let late;
    try {
      await page.goto('/hosting/machines/' + inventory.readable.id);
      await activate(page.getByRole('button', { name: /mosaic/ }));
      await expect(reason).toBeVisible();
      await expect(proof.getByRole('status')).toContainText('Reading…');
      await expect.poll(() => reads.applied).toBe(1);
      await expect(source.getByText('Pending commit', { exact: true }).locator('..').locator('code')).toHaveText(saved.pending);
      await expect(source.getByText('Last queued commit').locator('..').locator('code')).toHaveText(saved.commit);
      if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      await page.evaluate(() => document.fonts.ready);
      await capture(page, reason, 'history-hold', false);
      if (phone) await refresh.tap();
      else {
        // Entering via Tab gives Firefox the same keyboard focus indication as the desktop.
        const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
        await refresh.focus();
        await page.keyboard.press('Shift+' + tab);
        await page.keyboard.press(tab);
        await expect(refresh).toBeFocused();
        await page.keyboard.press('Enter');
      }
      await expect(proof.locator('code')).toHaveText(saved.commit);
      await expect(reason).toHaveCount(0);
      late = page.waitForResponse(response => response.request().postData()?.includes('query HostingAppliedRepositorySource') === true);
    } finally {
      release();
    }
    expect(await (await late).text()).toContain(settled);
    await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
    await expect(proof.locator('code')).toHaveText(saved.commit);
    await expect(proof.locator('time')).toHaveAttribute('datetime', '2026-12-11T18:01:00Z');
    await expect(source).not.toContainText(settled);
    await expect(source).not.toContainText('Pending commit');
    await expect(source.getByText('Last queued commit').locator('..').locator('code')).toHaveText(saved.pending);
    await capture(page, proof, 'latest-applied', false);
    if (!phone) await expect(refresh).toHaveCSS('outline-style', 'solid');
    await capture(page, refresh, 'refreshed-source', phone);
    expect(reads).toEqual({ saved: 2, applied: 2 });
    expect(watch.pageErrors).toEqual([]);
  });
}
