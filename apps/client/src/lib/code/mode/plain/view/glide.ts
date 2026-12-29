import { springMotion } from '$lib/motion/options';
import { motionPreference, type MotionPreference } from '$lib/motion/preference';

const msPerSecond = 1000;
/** Closer than this to the end, in pixels, the lane is there. */
const ARRIVED = 0.5;
/** Browsers round `scrollTop`; a larger difference is a real move. */
const ROUNDING = 1;
/** From farther away the text would only flash past, so the glide covers the last screens. */
const MOST_SCREENS = 2;
const SCROLL_KEYS = new Set(['ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End', ' ']);
const EDITORS = 'input, textarea, select, [contenteditable], [role="textbox"]';

function endOf(lane: HTMLElement): number {
  return Math.max(0, lane.scrollHeight - lane.clientHeight);
}

/**
 * Scrolls `lane` to its end with the `default` spring. The end is read on each frame, so it may grow meanwhile.
 * `onstop` runs once, when the lane arrives or the person takes over; under reduced motion that is before this
 * returns. The function it returns stops the glide without calling `onstop`.
 */
export function glideToEnd(lane: HTMLElement, onstop: () => void, preference: MotionPreference = motionPreference()): () => void {
  const motion = springMotion('default', preference.reduced);
  if (motion.type !== 'spring') {
    lane.scrollTop = lane.scrollHeight;
    onstop();
    return () => undefined;
  }

  // The token springs have no bounce (damping ratio 1), so this rate gives the exact place after any frame time.
  const rate = motion.damping / (2 * motion.mass);
  const listening = new AbortController();
  let frame = 0;
  let before: number | undefined;
  let velocity = 0;
  let height = lane.scrollHeight;
  lane.scrollTop = Math.max(lane.scrollTop, endOf(lane) - MOST_SCREENS * lane.clientHeight);
  let place = lane.scrollTop;
  let written = place;

  function cancel(): void {
    cancelAnimationFrame(frame);
    listening.abort();
  }

  function stop(): void {
    cancel();
    onstop();
  }

  function step(now: number): void {
    const seconds = (now - (before ?? now)) / msPerSecond;
    before = now;
    const top = lane.scrollTop;
    // Up with no change of the content is the person, by the scrollbar or a tool; other moves are the browser's.
    if (!lane.isConnected || (top < written - ROUNDING && lane.scrollHeight === height)) {
      stop();
      return;
    }
    if (Math.abs(top - written) > ROUNDING) place = top;
    height = lane.scrollHeight;
    const end = endOf(lane);
    const away = place - end;
    const drive = velocity + rate * away;
    const decay = Math.exp(-rate * seconds);
    const left = (away + drive * seconds) * decay;
    velocity = (velocity - rate * drive * seconds) * decay;
    if (Math.abs(left) <= ARRIVED) {
      lane.scrollTop = lane.scrollHeight;
      stop();
      return;
    }
    place = end + left;
    lane.scrollTop = place;
    written = lane.scrollTop;
    frame = requestAnimationFrame(step);
  }

  function key(event: KeyboardEvent): void {
    // In a text field these keys write or move the caret.
    if (event.target instanceof Element && event.target.closest(EDITORS)) return;
    if (SCROLL_KEYS.has(event.key)) stop();
  }

  const { signal } = listening;
  for (const name of ['wheel', 'touchstart', 'pointerdown'] as const) lane.addEventListener(name, stop, { passive: true, signal });
  document.addEventListener('keydown', key, { signal });
  frame = requestAnimationFrame(step);
  return cancel;
}
