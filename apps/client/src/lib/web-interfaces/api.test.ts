import { describe, expect, it } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { HubError } from '$lib/hub/hub';
import { webInterfacesApi } from './api';

const INPUT = { url: 'https://pve.lan:8006', label: 'Proxmox VE', openIn: 'ANIMA_TAB' } as const;

describe('webInterfacesApi (WEB-001)', () => {
  it('WEB-001: a hub error passes through as a result', async () => {
    const refused: HubError = { code: 'VALIDATION', message: 'Check the form.', fields: [{ field: 'url', message: 'Not a URL.' }] };
    const fake = fakeHub({ CreateWebInterface: refused });
    expect(await webInterfacesApi(fake.hub).create('d1', INPUT)).toEqual({ ok: false, error: refused });
  });
});
