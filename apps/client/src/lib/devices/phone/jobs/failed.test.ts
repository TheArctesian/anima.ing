// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { fakeHub } from '../../hub.fixture';
import FailedJobs from './FailedJobs.svelte';

const current = vi.hoisted(() => ({ hub: undefined as unknown }));
vi.mock('$lib/hub/context', () => ({ useHub: () => current.hub }));

it('M2-18: fetches a failure on demand, then refuses a retried job', async () => {
  const row = { id: 'work', state: 'FAILED', attempt: 1, type: 'Build', deviceId: 'mac', changedAt: '2026-12-21T12:00:00Z' };
  const job = { ...row, reason: 'Timeout' };
  const fake = fakeHub({
    PhoneFailedJobs: { jobs: { nodes: [row], pageInfo: { hasNextPage: false, endCursor: null } } },
    PhoneFailedJob: { job: { job } },
  });
  current.hub = fake.hub;
  const target = document.createElement('div');
  const app = mount(FailedJobs, { target, props: { names: new Map([['mac', 'Studio']]) } });
  try {
    await vi.waitFor(() => expect(target.textContent).toContain('Studio'));
    expect(fake.requests).toHaveLength(1);
    const button = target.querySelector('button');
    button?.click();
    await vi.waitFor(() => expect(target.textContent).toContain('Timeout'));
    button?.click();
    await vi.waitFor(() => expect(target.textContent).not.toContain('Timeout'));
    job.attempt = 2;
    button?.click();
    await vi.waitFor(() => expect(target.textContent).toContain('no longer available'));
    expect(target.textContent).not.toContain('Timeout');
  } finally {
    await unmount(app);
  }
});
