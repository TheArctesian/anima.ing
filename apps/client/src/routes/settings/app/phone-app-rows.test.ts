// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { DESKTOP_MAC, MOBILE, MOBILE_APPLE } from '$lib/platform/answers.fixture';
import type { Capabilities } from '$lib/platform/platform';
import PhoneAppRows from './PhoneAppRows.svelte';

const mocks = vi.hoisted(() => ({ platform: undefined as Capabilities | undefined }));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => mocks.platform }));

const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 27_0 like Mac OS X)';
const ANDROID = 'Mozilla/5.0 (Linux; Android 15; Pixel 8; wv)';
const MAC = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)';

afterEach(() => {
  vi.restoreAllMocks();
});

async function rows(platform: Capabilities, agent: string, hosted: boolean): Promise<string> {
  mocks.platform = platform;
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue(agent);
  const target = document.createElement('div');
  const app = mount(PhoneAppRows, { target, props: { hosted } });
  flushSync();
  const text = target.textContent;
  await unmount(app);
  return text;
}

it.each([
  { name: 'an iPhone on a hosted hub', platform: MOBILE_APPLE, agent: IPHONE, hosted: true, policy: true, remove: true },
  { name: 'an iPhone on a hub of the operator', platform: MOBILE_APPLE, agent: IPHONE, hosted: false, policy: true, remove: false },
  { name: 'an Android phone on a hosted hub', platform: MOBILE, agent: ANDROID, hosted: true, policy: true, remove: false },
  { name: 'a computer on a hosted hub', platform: DESKTOP_MAC, agent: MAC, hosted: true, policy: false, remove: false },
])('R-701: $name shows the rows that it can use', async ({ platform, agent, hosted, policy, remove }) => {
  const text = await rows(platform, agent, hosted);
  expect([text.includes('Privacy policy'), text.includes('Support'), text.includes('Delete account')]).toEqual([policy, policy, remove]);
});
