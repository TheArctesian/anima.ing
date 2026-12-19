import type { Progress } from '../steps/steps';

/** The stage that an opening session waits for (TRL-006). */
export type OpeningWait = 'hub' | 'waking' | 'device' | 'picture';

/** After this long at one stage, the tab says which stage it waits for. */
export const SLOW_STAGE_MS = 4000;

/** After this long with the gateway ready and no picture, the tab offers Reconnect. */
export const NO_PICTURE_MS = 15_000;

/**
 * The stage of an opening: the hub has not given a ticket; the hub sent a wake packet and the computer has not
 * answered; the hub has not reached the computer (the gateway is ready when the tunnel opens, K4 §4); or, for a
 * display, no first frame came. A terminal has no picture, so it waits for the computer until it is ready.
 */
export function openingWait(progress: Progress, display: boolean): OpeningWait | undefined {
  if (progress.stopped || progress.connected) return undefined;
  if (!progress.ticketed) return 'hub';
  if (!progress.opened) return progress.waking ? 'waking' : 'device';
  return display ? 'picture' : 'device';
}

const WAIT_TEXT: Readonly<Record<OpeningWait, (deviceName: string) => string>> = {
  hub: () => 'Still connecting to the hub',
  waking: (deviceName) => `Still waking ${deviceName}`,
  device: (deviceName) => `Still reaching ${deviceName}`,
  picture: () => 'Still waiting for the first picture',
};

/** Fixed text with the device's name as plain text; never text from the hub or the gateway (R-035). */
export function waitText(wait: OpeningWait, deviceName: string): string {
  return WAIT_TEXT[wait](deviceName);
}
