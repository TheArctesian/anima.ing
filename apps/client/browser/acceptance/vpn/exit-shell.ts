import type { Page } from '@playwright/test';
import { onOperations } from '../../gallery/steps';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { expect } from '../../test-hub';

// Only the synthetic shell sees these reads. Never forward an exit command, even an unexpected one.
function installExit({ origin, theme }: { origin: string; theme: string }) {
  localStorage.setItem('anima.theme', theme);
  localStorage.setItem('anima.vpn.last.' + origin + '.extension', 'on');
  Object.defineProperty(window, 'WebGL2RenderingContext', { value: undefined });
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
    invoke: (method: string, args?: { action?: string; request?: string }) => Promise<unknown>;
  };
  const fallback = shell.invoke;
  const actions: string[] = [];
  Reflect.set(window, 'exitActions', actions);
  let regions = 0;
  let checks = 0;
  function handleExit(input?: string) {
    if (input === 'status') {
      const stage = Number(sessionStorage.getItem('sample'));
      if (!stage) return { action: 'stop', value: '' };
      const address = stage > 6 ? '192.0.2.42' : '';
      const traffic = { seconds: stage * 2, latency: 17, download: stage * 4096, upload: stage * 2048, address };
      return { action: 'connect', value: 'Workshop', traffic };
    }
    actions.push('exit:' + String(input));
    if (input === 'diagnostics' && ++checks === 2) return { action: 'stop', value: 'Synthetic routes checked.' };
    throw new Error('Routing service unavailable');
  }

  function handleProvider(input?: string) {
    const request = JSON.parse(input ?? '{}') as { action: string; region?: string };
    actions.push('provider:' + request.action);
    if (request.action === 'regions' && ++regions === 2) return [{ city: 'Amsterdam', country: 'NL', id: 'ams' }];
    if (request.action === 'quotes' && request.region === 'ams') return [{ id: 'sample', monthly_cost: 7 }];
    throw new Error('Provider unavailable');
  }

  shell.invoke = async (name, args) => {
    if (name === 'link_status') return { joined: true, state: 'up', publicKey: 'fixture-local', path: 'direct' };
    if (name === 'link_exit') return handleExit(args?.action);
    if (name === 'cloud_hub_vpn') {
      actions.push('availability');
      return { version: 1, reason: 'inventory_unavailable' };
    }
    if (name === 'exit_cloud') return handleProvider(args?.request);
    if (name === 'cloud_vpn_operation' || name === 'link_join') {
      actions.push(name);
      throw new Error('Unexpected operation');
    }
    return fallback(name, args);
  };
}

export async function open(page: Page, theme: string) {
  await installDesktopShell(page.context(), EVERY_STATE);
  await page.context().addInitScript(installExit, { origin: HUB_ORIGIN, theme });
  await onOperations(page, ['LinkDevices'], route => {
    const node = {
      name: 'Workshop', address: '192.0.2.20', key: 'fixture-peer', fingerprint: 'sample-workshop', path: 'DIRECT',
      streams: 0, relay: null, expiresAt: null, lastPresent: new Date().toISOString(), lastHandshake: null, sentBytes: null, receivedBytes: null,
    };
    return route.fulfill({ json: { data: { linkDevices: [node] } } });
  });
  await page.goto('/vpn');
  await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
  await page.evaluate(async () => { await document.fonts.ready; });
}
