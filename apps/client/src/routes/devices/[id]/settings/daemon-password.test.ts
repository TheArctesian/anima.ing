// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { button, settle, show } from '../harness/page.harness';
import { ID, answers, device } from '../page.fixture.svelte';

async function openRow(protocol: 'rdp' | 'vnc'): Promise<void> {
  const toggle = document.querySelector<HTMLButtonElement>(`[data-connection="${protocol}"] [aria-expanded]`);
  if (toggle === null) throw new Error(`no ${protocol} row`);
  if (toggle.getAttribute('aria-expanded') !== 'true') toggle.click();
  await settle();
}

const sent = (fake: ReturnType<typeof fakeHub>, operation: string) => fake.requests.filter((request) => request.operation === operation);

describe('settings VNC password set by the daemon (LVS-001, LVS-006)', () => {
  function daemonDevice() {
    const base = device({ metricsSource: 'DAEMON' });
    return device({ metricsSource: 'DAEMON', vnc: { ...base.vnc, enabled: true, credentialStored: true, credentialSource: 'DAEMON' } });
  }

  it('LVS-001: a Linux device whose daemon set the password has no field to type it, and says the computer manages it', async () => {
    await show(answers({ Device: { device: daemonDevice() } }), '?tab=settings&section=vnc');
    await openRow('vnc');
    const row = document.querySelector('[data-connection="vnc"]');
    expect(row?.textContent).toContain('The computer manages this password.');
    expect(document.getElementById('device-vnc-password')).toBeNull();
    expect([...(row?.querySelectorAll('button') ?? [])].some((each) => each.textContent.trim() === 'Add password' || each.textContent.trim() === 'Replace')).toBe(false);
  });

  it('LVS-006: Make a new password asks the hub, sends no password, and shows the answer', async () => {
    const fake = await show(
      answers({
        Device: { device: daemonDevice() },
        SetUpScreenSharing: { setUpScreenSharing: { state: 'SET', message: null } },
      }),
      '?tab=settings&section=vnc',
    );
    await openRow('vnc');
    button('Make a new password', '[data-connection="vnc"]').click();
    await settle();
    expect(sent(fake, 'SetUpScreenSharing')).toEqual([{ operation: 'SetUpScreenSharing', variables: { deviceId: ID } }]);
    expect(sent(fake, 'SetVncCredential')).toEqual([]);
    expect([...document.querySelectorAll('[data-connection="vnc"] [role="status"]')].map((each) => each.textContent)).toContain('The computer turned on screen sharing with a new VNC password.');
  });

  it('LVS-006: a Linux device with no daemon keeps the password field', async () => {
    const base = device();
    await show(answers({ Device: { device: device({ vnc: { ...base.vnc, enabled: true } }) } }), '?tab=settings&section=vnc');
    await openRow('vnc');
    expect(document.querySelector('[data-connection="vnc"]')?.textContent).not.toContain('Make a new password');
    button('Add password', '[data-connection="vnc"]');
  });
});
