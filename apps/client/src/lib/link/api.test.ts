import { expect, it, vi } from 'vitest';
import { createHub, NO_HUB_ADDRESS } from '$lib/hub/hub';
import { linkApi } from './api';

const BASIC = { key: 'laptop', fingerprint: 'abcdef01', name: 'Laptop', address: '100.64.0.2', path: 'DIRECT', relay: null, expiresAt: null, streams: 1 };
const PRESENT = { ...BASIC, lastPresent: '2026-12-01T12:00:00Z' };
const COUNTED = { ...PRESENT, sentBytes: 123, receivedBytes: 321, lastHandshake: null };

function listed(device: typeof BASIC) {
  return { data: { linkDevices: [device] } };
}

function unknown(field: string) {
  return { errors: [{ message: `Unknown field "${field}" on type "LinkDevice".` }] };
}

async function read(...answers: unknown[]) {
  const fetch = vi.fn<typeof globalThis.fetch>();
  for (const answer of answers) fetch.mockResolvedValueOnce(Response.json(answer));
  const hub = createHub({ address: NO_HUB_ADDRESS, token: async () => null, fetch });
  const result = await linkApi(hub).devices();
  await hub.close();
  const queries = fetch.mock.calls.map(([, init]) => (JSON.parse(String(init?.body)) as { query: string }).query);
  return { result, queries };
}

it('LNK-019 keeps traffic on a current hub in a single read', async () => {
  const { result, queries } = await read(listed(COUNTED));
  expect(result).toEqual({ ok: true, value: [COUNTED] });
  expect(queries).toEqual([expect.stringContaining('sentBytes')]);
});

it('LNK-004 keeps the presence used by VPN when the hub cannot report traffic', async () => {
  const { result, queries } = await read(unknown('sentBytes'), listed(PRESENT));
  expect(result).toEqual({ ok: true, value: [PRESENT] });
  expect(queries).toHaveLength(2);
  expect(queries[1]).toContain('lastPresent');
  expect(queries[1]).not.toMatch(/sentBytes|receivedBytes|lastHandshake/u);
});

it('LNK-004 still lists devices without inventing presence on an older hub', async () => {
  const { result, queries } = await read(unknown('sentBytes'), unknown('lastPresent'), listed(BASIC));
  expect(result).toEqual({ ok: true, value: [BASIC] });
  expect(queries).toHaveLength(3);
  expect(queries[2]).toContain('fingerprint');
  expect(queries[2]).not.toMatch(/lastPresent|sentBytes|receivedBytes|lastHandshake/u);
});

it.each(['UNAVAILABLE', 'UNAUTHENTICATED', 'FORBIDDEN', 'INTERNAL'])('FRN-009 stops on %s at either read', async (code) => {
  const refusal = { errors: [{ message: 'Stopped', extensions: { code } }] };
  for (const answers of [[refusal], [unknown('sentBytes'), refusal]]) {
    const { result, queries } = await read(...answers);
    expect(result).toEqual({ ok: false, error: { code, message: 'Stopped' } });
    expect(queries).toHaveLength(answers.length);
  }
});
