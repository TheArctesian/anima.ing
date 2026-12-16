// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { readiness } from './readiness';

it('separates a permitted sign-in source from a usable execution target', async () => {
  const { hub } = fakeHub({
    MobileRemoteTargets: { agentThreadStartTargets: [{ device: 'other', program: 'codex' }] },
    CodeSignInSources: { agentSignInSources: [
      { deviceId: 'source', state: 'SIGNED_IN', program: 'claude_code', copy: 'PERMITTED' },
    ] },
  });
  const result = await readiness(hub, 'source', false);
  expect(result.ready).toBe(false);
  expect(result.programs[1]).toMatchObject({ offered: false, signIn: 'Signed in · sharing allowed' });
});
