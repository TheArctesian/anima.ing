import type { Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

const session = '36d7a8ef-1664-4f46-bd24-53ef37e5ba9a';
const other = '36d7a8ef-1664-4f46-bd24-53ef37e5ba9b';
const line = (sequence: number, text: string, cut = false) => ({ sequence: String(sequence), text, cut });

export async function followFixture(page: Page) {
  let request = '';
  let starts = 0;
  let stops = 0;
  let status = 0;
  let containerId = '';
  const cursors: (string | null)[] = [];
  const receipt = (state: string) => ({
    deviceId: DEVICE_IDS.gpuBox, containerId, followId: session, state, reason: null, expiresAt: '2027-01-01T00:00:00Z',
  });
  await onOperations(page, ['StartContainerFollow'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { requestId: string; containerId: string } };
    expect(variables).toMatchObject({ deviceId: DEVICE_IDS.gpuBox, tail: 200 });
    expect(variables.requestId).toMatch(/^[a-f0-9-]{36}$/u);
    expect(variables.containerId).toMatch(/^[a-f0-9]{64}$/u);
    expect(variables.requestId).not.toBe(request);
    request = variables.requestId;
    containerId = variables.containerId;
    starts++;
    if (starts === 1) return route.abort('failed');
    return route.fulfill({ json: { data: { startContainerFollow: receipt('PENDING') } } });
  });
  await onOperations(page, ['ContainerFollowStatus'], route => {
    expect(route.request().postDataJSON()).toMatchObject({ variables: { requestId: request } });
    status++;
    return route.fulfill({ json: { data: { containerFollowStatus: receipt('PENDING') } } });
  });
  await onOperations(page, ['ContainerFollowPage'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { after: string | null; followId: string } };
    expect(variables.followId).toBe(session);
    cursors.push(variables.after);
    const answer = (data: object) => route.fulfill({ json: { data: { pageContainerFollow: {
      entries: [], nextCursor: null, gap: null, receipt: receipt('FOLLOWING'), ...data,
    } } } });
    if (starts === 2) return answer({ receipt: { ...receipt('FOLLOWING'), followId: other }, entries: [line(1, 'Other follow')] });
    if (starts === 3) return answer({ receipt: receipt('ENDED'), gap: { reason: 'SOURCE_RESET', earliestSequence: null } });
    if (cursors.length === 1) return answer({
      nextCursor: 'first', gap: { reason: 'RETENTION', earliestSequence: '7' },
      entries: [line(7, 'Starting worker'), line(8, 'job-' + 'x'.repeat(42), true)],
    });
    if (cursors.length === 2) return route.abort('failed');
    return answer({ nextCursor: 'next', entries: [line(8, 'Duplicate'), line(9, 'Worker ready')] });
  });
  await onOperations(page, ['StopContainerFollow'], route => {
    expect(route.request().postDataJSON()).toMatchObject({ variables: { followId: session } });
    stops++;
    return route.fulfill({ json: { data: { stopContainerFollow: receipt('ENDED') } } });
  });
  return { counts: () => ({ starts, stops, status }), cursors };
}
