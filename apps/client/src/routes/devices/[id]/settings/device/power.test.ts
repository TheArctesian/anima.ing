// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { settle, show } from '../../harness/page.harness';
import { ID, answers, device } from '../../page.fixture.svelte';

const setting = (effective: string, state: string | null) => ({ effective, state });
const read = (effective: string, state: string | null) => ({ KeepAwakeSetting: { device: { keepAwake: setting(effective, state) } } });

function control(): HTMLSelectElement {
  const found = document.getElementById('device-keep-awake');
  if (!(found instanceof HTMLSelectElement)) throw new Error('no Keep awake control');
  return found;
}

const section = () => document.querySelector('[data-section="device-settings-power"]');

async function choose(mode: string): Promise<void> {
  control().value = mode;
  control().dispatchEvent(new Event('change', { bubbles: true }));
  await settle();
}

afterEach(() => { vi.useRealTimers(); });

describe('settings tab: Power, keep awake', () => {
  it('shows the mode that applies and what the computer does now, and saves a choice at once', async () => {
    const chosen = { SetDeviceKeepAwake: { setDeviceKeepAwake: setting('ALWAYS', 'ON_BATTERY') } };
    const fake = await show(answers({ ...read('ON_MAINS', 'ON_BATTERY'), ...chosen }), '?tab=settings');
    expect([...control().options].map((option) => option.text)).toEqual(['Never', 'On mains power', 'Always']);
    expect(control().value).toBe('ON_MAINS');
    expect(section()?.textContent).toContain('It runs on its battery now');
    await choose('ALWAYS');
    expect(fake.requests.filter((request) => request.operation === 'SetDeviceKeepAwake')).toEqual([
      { operation: 'SetDeviceKeepAwake', variables: { deviceId: ID, mode: 'ALWAYS' } },
    ]);
    expect(control().value).toBe('ALWAYS');
    expect(section()?.textContent).toContain('follows this in a few seconds');
    expect(section()?.textContent).toContain('Closing the lid of a laptop still makes it sleep');
  });

  it('reads the state again until the daemon followed the choice, then stops', async () => {
    vi.useFakeTimers();
    const given = answers(read('ALWAYS', 'OFF'));
    const fake = await show(given, '?tab=settings');
    const reads = () => fake.requests.filter((request) => request.operation === 'KeepAwakeSetting').length;
    expect(reads()).toBe(1);
    Object.assign(given, read('ALWAYS', 'HELD'));
    await vi.advanceTimersByTimeAsync(5000);
    await settle();
    expect(section()?.textContent).toContain('Awake now');
    await vi.advanceTimersByTimeAsync(60_000);
    expect(reads()).toBe(2);
  });

  it('a refused choice goes back to the stored mode and says why', async () => {
    const refused = { SetDeviceKeepAwake: { code: 'UNAVAILABLE', message: 'The database is unreachable.' } };
    await show(answers({ ...read('NEVER', 'OFF'), ...refused }), '?tab=settings');
    await choose('ALWAYS');
    expect(control().value).toBe('NEVER');
    expect(section()?.querySelector('[role="alert"]')?.textContent).toBe('The database is unreachable.');
  });

  it('a device whose daemon does not take the setting says what to do, and offers no choice', async () => {
    await show(answers(read('NEVER', null)), '?tab=settings');
    expect(control().disabled).toBe(true);
    expect(section()?.textContent).toContain('Install or update the Anima daemon');
  });

  it('a phone, a tablet and the hub of a hosted account have no Power section and no index entry', async () => {
    for (const change of [{ os: 'ANDROID' }, { os: 'IPADOS' }, { os: 'OTHER', kind: 'phone' }, { kind: 'hub' }] as const) {
      document.body.innerHTML = '';
      const fake = await show(answers({ Device: { device: device(change) } }), '?tab=settings');
      expect(section(), JSON.stringify(change)).toBeNull();
      expect(document.querySelector('a[href="#device-settings-power"]')).toBeNull();
      expect(fake.requests.some((request) => request.operation === 'KeepAwakeSetting')).toBe(false);
    }
  });
});
