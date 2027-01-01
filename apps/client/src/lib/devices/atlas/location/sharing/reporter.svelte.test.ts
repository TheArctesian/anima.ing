// @vitest-environment jsdom
import { mount, tick, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { mobileSharing, sendPosition } from '$lib/desktop/daemon/location/position';
import { useHub } from '$lib/hub/context';
import { currentMobileHost } from '$lib/metrics/mobile/report';
import { fakeHub } from '../../../hub.fixture';
import { device } from '../../../screen/screen.fixture.svelte';
import MobileLocation from '../MobileLocation.svelte';
import { reporter } from '../reporter.svelte';

vi.mock('$lib/hub/context', () => ({ useHub: vi.fn() }));
vi.mock('$lib/metrics/mobile/report', () => ({ currentMobileHost: vi.fn(), watchMobileMetrics: vi.fn() }));
vi.mock('$lib/desktop/daemon/location/position', () => ({
  mobileSharing: vi.fn(async () => undefined), sendPosition: vi.fn(),
}));

const { hub } = fakeHub();
const origin = hub.address.origin;
const key = 'anima.share-machine-position.' + origin;
const phone = device('phone');
let stop: () => void;
let view: ReturnType<typeof mount>;

beforeEach(() => {
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Android');
  vi.mocked(useHub).mockReturnValue(hub);
  vi.mocked(currentMobileHost).mockResolvedValue(phone.host);
});

afterEach(async () => {
  stop?.();
  if (view) await unmount(view);
  document.body.replaceChildren();
  localStorage.clear();
  vi.restoreAllMocks();
  vi.resetAllMocks();
});

async function show(devices = [phone]) {
  stop = reporter.start(origin);
  view = mount(MobileLocation, { target: document.body, props: { devices } });
  await tick();
  const box = document.querySelector<HTMLInputElement>('input[type=checkbox]');
  const status = document.querySelector('[role=status]');
  if (!box || !status) throw new Error('Missing location controls');
  expect(box.getAttribute('aria-describedby')).toBe(status.id);
  return { box, status };
}

it('withdraws a rejected phone request and saves consent only after a successful retry', async () => {
  vi.mocked(mobileSharing).mockRejectedValueOnce(new Error('permission denied'));
  const { box, status } = await show();
  expect(mobileSharing).not.toHaveBeenCalled();
  box.click();
  await tick();
  expect(vi.mocked(mobileSharing).mock.calls).toEqual([[origin, phone.id, true], [origin, phone.id, false]]);
  expect(box.checked).toBe(false);
  expect(status.textContent).toContain('Check location permission and device enrollment.');
  expect(localStorage.getItem(key)).toBeNull();
  box.click();
  await tick();
  expect(box.checked).toBe(true);
  expect(status.textContent).toContain('Sharing while the system allows background updates.');
  expect(localStorage.getItem(key)).toBe(phone.id);
  expect(sendPosition).not.toHaveBeenCalled();
});

it('ignores a delayed grant after revocation and keeps the warning when the phone cannot confirm stop', async () => {
  const grant = Promise.withResolvers<undefined>();
  vi.mocked(mobileSharing).mockReturnValueOnce(grant.promise).mockRejectedValueOnce(new Error('offline'));
  const { box, status } = await show();
  box.click();
  await tick();
  expect(status.textContent).toContain('Waiting for system location');
  expect(localStorage.getItem(key)).toBeNull();
  box.click();
  await tick();
  expect(mobileSharing).toHaveBeenLastCalledWith(origin, phone.id, false);
  grant.resolve(undefined);
  await tick();
  expect(box.checked).toBe(false);
  expect(localStorage.getItem(key)).toBeNull();
  expect(status.textContent).toContain('Could not confirm stop. Check system location settings.');
});

it('lets an unlinked phone clear saved consent and moves focus to feedback as the control disappears', async () => {
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('iPhone');
  localStorage.setItem(key, phone.id);
  localStorage.setItem(key + '.other', 'other');
  const { box, status } = await show([]);
  expect(box.checked).toBe(true);
  expect(mobileSharing).toHaveBeenCalledWith(origin, phone.id, true);
  box.focus();
  box.click();
  await tick();
  expect(mobileSharing).toHaveBeenLastCalledWith(origin, phone.id, false);
  expect(localStorage.getItem(key)).toBeNull();
  expect(localStorage.getItem(key + '.other')).toBe('other');
  expect(box.isConnected).toBe(false);
  expect(document.activeElement).toBe(status);
  expect(status.textContent).toContain('Saved location sharing preference cleared.');
});
