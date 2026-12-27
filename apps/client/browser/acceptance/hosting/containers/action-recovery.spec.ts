import type { Locator, Page } from '@playwright/test';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true });

const id = '0190a000-0000-7000-8000-000000000022';
const machine = inventory.readable;
const container = {
  id: 'a'.repeat(64), name: 'paper-web', image: 'example.invalid/paper:1', state: 'RUNNING',
  health: 'HEALTHY', status: 'Up 3 hours', actionsAvailable: true, ports: [], createdAt: null,
  managedApplicationId: null, composeProject: null, composeService: null, composeProjectState: null,
  composeWorkingDir: null, composeFiles: [], composeAdopted: false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
};

async function interrupted(page: Page, replaced: boolean) {
  const writes: unknown[] = [];
  const checks: unknown[] = [];
  const reads: unknown[] = [];
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['HostingMachines'], route => route.fulfill({ json: { data: { devices: {
    edges: [{ node: { ...machine, status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } } }],
    pageInfo: { hasNextPage: false, endCursor: null },
  } } } }));
  await onOperations(page, ['HostingApplies'], route => route.fulfill({ json: { data: { applicationApplies: [] } } }));
  await onOperations(page, ['Containers'], async route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (reads.length === 2) {
      return route.fulfill({ json: { errors: [{ message: 'Health unavailable.', extensions: { code: 'CONFLICT' } }] } });
    }
    if (reads.length > 2) await pending;
    const current = reads.length === 1 ? container : { ...container, id: replaced ? 'b'.repeat(64) : container.id, health: 'STARTING', status: 'Up 1 second' };
    return route.fulfill({ json: { data: { containers: [current] } } });
  });
  await onOperations(page, ['QueueContainerAction'], route => {
    writes.push((route.request().postDataJSON() as { variables: unknown }).variables);
    return route.fulfill({ json: { data: { queueContainerAction: { id, state: 'queued', reason: null } } } });
  });
  await onOperations(page, ['ContainerActionStatus'], route => {
    checks.push((route.request().postDataJSON() as { variables: unknown }).variables);
    const containerAction = { id: checks.length === 1 ? inventory.other : id, state: 'done', reason: null };
    return route.fulfill({ json: { data: { containerAction } } });
  });
  return { writes, checks, reads, release };
}

async function checkFooter(button: Locator) {
  await expect(button).toBeInViewport({ ratio: 1 });
  expect(await button.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
}

// Advancing the action poll clock does not finish WebKit's compositor animations.
// Observe the real entrance before Svelte removes its keyframes, then check both layers.
async function openAction(actions: Locator, phone: boolean, reduced: boolean) {
  const page = actions.page();
  const intro = await page.evaluateHandle(() => {
    const state = { ended: false, fades: false, scales: false };
    document.addEventListener('introend', event => {
      const node = event.target;
      if (!(node instanceof HTMLElement) || node.getAttribute('role') !== 'dialog') return;
      const frames = node.getAnimations().flatMap(animation =>
        animation.effect instanceof KeyframeEffect ? animation.effect.getKeyframes() : []);
      state.fades = frames.some(frame => Number(frame['opacity']) === 0);
      state.scales = frames.some(frame => Number(frame['scale']) < 1);
      state.ended = true;
    }, true);
    return state;
  });
  if (phone) await actions.tap();
  else await actions.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'paper-web on atlas' });
  await expect.poll(() => intro.jsonValue()).toEqual({ ended: true, fades: true, scales: !reduced });
  await intro.dispose();
  await expect(dialog).toHaveCSS('opacity', '1');
  await expect(dialog).toHaveCSS('scale', 'none');
  await expect(page.locator('.portal > .scrim')).toHaveCSS('opacity', '1');
  return dialog;
}

const profiles = [
  [1280, 'dark', 'reduce'], [800, 'light', 'reduce'], [320, 'light', 'reduce'], [800, 'light', 'no-preference'],
] as const;
for (const [width, theme, reducedMotion] of profiles) {
  const phone = width === 320;
  test.describe('H81 action recovery at ' + String(width) + (reducedMotion === 'reduce' ? '' : ' full motion'), () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone, reducedMotion });
    test('reject a different status receipt and recover health without repeating a restart', async ({ page, watch }, info) => {
      const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
      const { writes, checks, reads, release } = await interrupted(page, width === 800);
      await page.clock.install();
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/hosting');
      await activate(page.getByRole('radio', { name: 'Containers', exact: true }));
      const actions = page.getByRole('button', { name: 'Actions for paper-web' });
      const dialog = await openAction(actions, phone, reducedMotion === 'reduce');
      await dialog.getByRole('combobox', { name: 'Action' }).selectOption('RESTART');
      await expect(dialog).toContainText('This can interrupt requests to the container.');
      await activate(dialog.getByRole('button', { name: 'Queue restart' }));
      const close = dialog.getByRole('button', { name: 'Close', exact: true });
      await expect(dialog).toContainText(id);
      await page.clock.fastForward(2500);
      await expect(dialog.getByRole('alert')).toContainText('The action result is unavailable.');
      await expect(dialog).not.toContainText('Completed.');
      expect(reads).toHaveLength(1);
      await page.screenshot({ path: info.outputPath('status.png'), scale: 'css' });
      if (!phone) await expect(dialog.getByRole('status')).toBeFocused();
      await activate(dialog.getByRole('button', { name: 'Check status' }));
      const health = dialog.getByRole('region', { name: 'Current container health' });
      await expect(health.getByRole('alert')).toHaveText('Health unavailable.');
      await expect(dialog).toContainText('Completed.');
      await page.screenshot({ path: info.outputPath('health.png'), scale: 'css' });
      if (!phone) await expect(dialog.getByRole('status')).toBeFocused();
      const retry = dialog.getByRole('button', { name: 'Read health again' });
      if (phone) await checkFooter(retry);
      try {
        await activate(retry);
        await expect(health).toContainText('Reading atlas');
        if (!phone) await page.keyboard.press('Enter');
        await expect(retry).toBeDisabled();
        if (width === 800) await close.focus();
      } finally {
        release();
      }
      if (width === 800) await expect(health).toContainText('The device no longer lists this container ID.');
      else await expect(health).toContainText(/Starting.*Up 1 second/);
      await expect(retry).toHaveCount(0);
      await page.screenshot({ path: info.outputPath('recovered.png'), scale: 'css' });
      if (phone) await checkFooter(close);
      else await expect(width === 800 ? close : health).toBeFocused();
      await activate(close);
      await expect(dialog).toHaveCount(0);
      if (width === 800) {
        await expect(actions).toBeVisible();
        await expect(page.getByRole('table', { name: 'Containers across machines' })).toBeFocused();
      } else if (!phone) await expect(actions).toBeFocused();
      expect(writes).toEqual([{ input: { deviceId: machine.id, containerId: container.id, action: 'RESTART' } }]);
      expect(checks).toEqual([{ id }, { id }]);
      expect(reads).toEqual(Array(3).fill({ deviceId: machine.id }));
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
