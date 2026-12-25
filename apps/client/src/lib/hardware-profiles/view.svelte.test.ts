// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import type { HardwareProfile, HardwareProfileCalls } from './api';
import HardwareProfiles from './HardwareProfiles.svelte';
import { HardwareProfileStore } from './store.svelte';

const NOTICE = 'For Anima OS only. The profile adds the firmware and the drivers of one GPU vendor to the system of an Anima OS computer.';

const PROFILES: readonly HardwareProfile[] = [
  { name: 'amd', vendor: 'AMD', pciVendor: '0x1002', firmware: ['amdgpu', 'radeon'], graphicsPackages: [], reviewed: true, notice: NOTICE },
  { name: 'intel', vendor: 'Intel', pciVendor: '0x8086', firmware: ['i915', 'xe'], graphicsPackages: ['intel-media-driver'], reviewed: true, notice: NOTICE },
];

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

function calls(answers: HubResult<readonly HardwareProfile[]>[]): HardwareProfileCalls & { asked: number } {
  const fake = {
    asked: 0,
    profiles: () => {
      const answer = answers[Math.min(fake.asked, answers.length - 1)];
      fake.asked += 1;
      if (answer === undefined) throw new Error('no answer');
      return Promise.resolve(answer);
    },
  };
  return fake;
}

async function open(fake: HardwareProfileCalls): Promise<HardwareProfileStore> {
  const store = new HardwareProfileStore(fake);
  app = mount(HardwareProfiles, { target: document.body, props: { store } });
  await store.load();
  flushSync();
  return store;
}

const cells = () => [...document.querySelectorAll('tbody tr')].map((row) => [...row.querySelectorAll('th, td')].map((cell) => cell.textContent.trim()));

it('AOS-051: the section lists each profile with its facts and says that the profiles are for Anima OS only', async () => {
  await open(calls([{ ok: true, value: PROFILES }]));
  expect(document.querySelector('h2')?.textContent).toBe('Hardware profiles');
  expect(document.querySelector('.note')?.textContent).toBe(NOTICE);
  expect(cells()).toEqual([
    ['AMD amd', '0x1002', 'amdgpu, radeon', 'None', 'Reviewed by Anima'],
    ['Intel intel', '0x8086', 'i915, xe', 'intel-media-driver', 'Reviewed by Anima'],
  ]);
  expect(document.querySelector('button')).toBeNull();
});

it('AOS-051: a failed read says why and reads again on Try again', async () => {
  const fake = calls([
    { ok: false, error: { code: 'UNAVAILABLE', message: 'The hub did not answer.' } },
    { ok: true, value: PROFILES },
  ]);
  await open(fake);
  expect(document.querySelector('[role="alert"]')?.textContent).toContain('The hub did not answer.');
  const retry = [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === 'Try again');
  retry?.click();
  await Promise.resolve();
  await Promise.resolve();
  flushSync();
  expect(fake.asked).toBe(2);
  expect(cells()).toHaveLength(2);
});
