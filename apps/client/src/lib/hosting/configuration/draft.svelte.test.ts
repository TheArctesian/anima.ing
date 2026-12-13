// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import { invalidateSession } from '$lib/access/session';
import RecordedConfiguration from './RecordedConfiguration.svelte';
import type { Configuration, ConfigurationCalls } from './api';
import { validPolicy, verified } from './declaration';

const applicationId = '0190a000-0000-7000-8002-000000000011';
const deviceId = '0190a000-0000-7000-8002-000000000101';
const version = '0190a000-0000-7000-8002-000000000021';
const record = { version, recordedAt: '2026-12-11T18:00:00Z', services: [{ service: 'api', restartPolicy: null }] };
const row: Configuration = { applicationId, deviceId, state: 'RECORDED', recorded: record };
const success = { ok: true, value: row } as const;

it('H89 accepts only verified declarations and lossless decimal limits', () => {
  expect(verified(row, applicationId, deviceId)).toBe(true);
  for (const replacement of [
    { deviceId: version }, { state: 'UNAVAILABLE' }, { recorded: null },
    { recorded: { ...record, services: [...record.services, ...record.services] } },
    { recorded: { ...record, services: [{ service: 'api', restartPolicy: {} }] } },
    { recorded: { ...record, recordedAt: 'bad' } },
  ]) expect(verified({ ...row, ...replacement } as Configuration, applicationId, deviceId)).toBe(false);
  for (const failureLimit of [null, '0', '18446744073709551615']) expect(validPolicy({ mode: 'ON_FAILURE', failureLimit })).toBe(true);
  for (const failureLimit of ['01', '', '-1', '+1', '18446744073709551616']) expect(validPolicy({ mode: 'ON_FAILURE', failureLimit })).toBe(false);
  expect(validPolicy({ mode: 'ALWAYS', failureLimit: '0' })).toBe(false);
});

async function settle(): Promise<void> {
  flushSync();
  await Promise.resolve();
  flushSync();
}

async function draft() {
  const read = vi.fn<ConfigurationCalls['read']>().mockResolvedValue(success);
  const target = document.createElement('div');
  const instance = mount(RecordedConfiguration, { target, props: { calls: { read }, applicationId, deviceId } });
  const click = async (label: string) => {
    const button = Array.from(target.querySelectorAll('button')).find((one) => one.textContent.trim() === label);
    expect(button).toBeDefined();
    button?.click();
    await settle();
  };
  const select = (index: number, value: string) => {
    const input = target.querySelectorAll('select').item(index);
    input.value = value;
    input.dispatchEvent(new Event('change', { bubbles: true }));
    flushSync();
  };
  await click('Read configuration');
  await click('Compare a restart policy');
  select(0, 'api');
  select(1, 'NO');
  return { target, read, click, select, close: () => unmount(instance) };
}

it('H89 clears late comparisons on edit and session replacement with unchanged IDs', async () => {
  const view = await draft();
  try {
    const old = Promise.withResolvers<HubResult<Configuration | null>>();
    view.read.mockReturnValueOnce(old.promise);
    await view.click('Compare');
    view.select(1, 'ALWAYS');
    old.resolve(success);
    await settle();
    expect(view.target.textContent).not.toContain('Different');
    await view.click('Compare');
    expect(view.target.textContent).toContain('Different');
    const delayed = Promise.withResolvers<HubResult<Configuration | null>>();
    view.read.mockReturnValueOnce(delayed.promise);
    await view.click('Compare');
    expect(view.target.textContent).not.toContain('Different');
    invalidateSession();
    delayed.resolve(success);
    await settle();
    expect(view.target.querySelector('select')).toBeNull();
    expect(view.target.textContent).not.toContain(version);
    expect(view.read.mock.calls).toEqual(Array.from({ length: 4 }, () => [applicationId, deviceId]));
  } finally {
    await view.close();
  }
});

it('H89 discards a stale version or unavailable grant and keeps independent drafts isolated', async () => {
  const first = await draft();
  const second = await draft();
  try {
    first.read.mockResolvedValueOnce({ ok: true, value: { ...row, recorded: { ...record, version: deviceId } } });
    await first.click('Compare');
    expect(first.target.textContent).toContain('Configuration changed');
    expect(first.target.querySelector('select')).toBeNull();
    expect(second.target.querySelector('select')?.value).toBe('api');
    second.read.mockResolvedValueOnce({ ok: true, value: null });
    await second.click('Compare');
    expect(second.target.querySelector('select')).toBeNull();
    expect(second.target.textContent).not.toContain(version);
  } finally {
    await first.close();
    await second.close();
  }
});

it('H89 rejects a changed declaration under an unchanged version', async () => {
  const view = await draft();
  try {
    const services = [{ service: 'api', restartPolicy: { mode: 'NO', failureLimit: null } }] as const;
    view.read.mockResolvedValueOnce({ ok: true, value: { ...row, recorded: { ...record, services: [...services] } } });
    await view.click('Compare');
    expect(view.target.textContent).toContain('Configuration changed');
    expect(view.target.textContent).not.toContain('Identical');
    expect(view.target.querySelector('select')).toBeNull();
  } finally {
    await view.close();
  }
});
