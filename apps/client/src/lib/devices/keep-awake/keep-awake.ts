import { isHubDevice } from '$lib/devices/actions/actions';
import type { KeepAwakeMode, KeepAwakeState, OperatingSystem } from '$lib/hub/generated/graphql';
import type { KeepAwake } from './api';

export const MODES: readonly { readonly value: KeepAwakeMode; readonly label: string }[] = [
  { value: 'NEVER', label: 'Never' },
  { value: 'ON_MAINS', label: 'On mains power' },
  { value: 'ALWAYS', label: 'Always' },
];

/** Not a phone or a tablet, which the owner carries, and not the container of a hosted hub. */
export function canStayAwake(device: { readonly kind: string; readonly os: OperatingSystem }): boolean {
  const carried = device.os === 'IPADOS' || device.os === 'ANDROID' || device.kind === 'phone' || device.kind === 'tablet';
  return !carried && !isHubDevice(device);
}

const HOLDING: readonly KeepAwakeState[] = ['HELD', 'HELD_IDLE'];

/** The last state of the daemon does not fit the mode, so the daemon has not followed it yet. */
export function isPending({ effective, state }: KeepAwake): boolean {
  if (state === null || state === 'UNSUPPORTED') return false;
  if (effective === 'NEVER') return state !== 'OFF';
  return state === 'OFF' || (effective === 'ALWAYS' && !HOLDING.includes(state) && state !== 'UNAVAILABLE');
}

const LID = 'Closing the lid of a laptop still makes it sleep.';

const STATE_TEXT: Record<KeepAwakeState, string> = {
  HELD: `Awake now. The display can still sleep. ${LID}`,
  HELD_IDLE: `Awake now, but the power settings of its desktop can still make it sleep. ${LID}`,
  OFF: 'This computer sleeps as its own power settings say.',
  ON_BATTERY: 'It runs on its battery now, so it can sleep.',
  POWER_UNKNOWN: 'Anima cannot read its power source, so it can sleep. Choose Always to keep it awake.',
  UNAVAILABLE: 'The system of this computer did not let Anima keep it awake.',
  UNSUPPORTED: 'Anima cannot keep this kind of system awake yet.',
};

/** What the computer does now, for the line under the setting. */
export function describeKeepAwake(setting: KeepAwake, silent: boolean): string {
  if (setting.state === null) return 'Install or update the Anima daemon on this device to use this.';
  if (silent) return 'This device does not answer now. It follows this setting when it is back.';
  if (isPending(setting)) return `The computer follows this in a few seconds. ${LID}`;
  return STATE_TEXT[setting.state];
}
