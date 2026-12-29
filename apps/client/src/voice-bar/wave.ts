import type { Attachment } from 'svelte/attachments';
import { ambientAllowedNow } from '$lib/motion/ambient';
import { motionPreference } from '$lib/motion/preference';

const RISE_MS = 700;
const LOW = 0.15;

/** The bars of the mark that shows an open microphone. They move only in a visible window without reduced motion (MOT-011). */
export const wave: Attachment<HTMLElement> = (host) => {
  if (!ambientAllowedNow(motionPreference())) return;
  const bars = [...host.children].map((bar, index) =>
    bar.animate([{ transform: `scaleY(${String(LOW)})` }, { transform: 'scaleY(1)' }], {
      duration: RISE_MS,
      delay: -((index * 137) % RISE_MS),
      direction: 'alternate',
      easing: 'ease-in-out',
      iterations: Infinity,
    }),
  );
  return () => {
    for (const bar of bars) bar.cancel();
  };
};
