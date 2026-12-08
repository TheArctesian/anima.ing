import { untrack } from 'svelte';
import { motionPreference } from '../preference';
import { canPaceStream, nextStreamFrame, StreamReveal } from './reveal';

/** The view reads a visible prefix. The timeline still receives the full runner text. */
export function streamText(read: () => string) {
  const initial = untrack(read);
  const reveal = new StreamReveal(initial);
  const motion = motionPreference();
  const enabled = (): boolean => !motion.reduced && canPaceStream();
  let shown = $state(initial);
  let request: number | null = null;
  let previous: number | null = null;

  function stop(): void {
    if (request !== null) cancelAnimationFrame(request);
    request = null;
    previous = null;
  }

  function frame(now: number): void {
    request = null;
    const next = nextStreamFrame(previous, now);
    if (next !== null) {
      previous = next;
      shown = reveal.sample(performance.now(), shown);
    }
    if (reveal.pending) request = requestAnimationFrame(frame);
  }

  $effect(() => {
    const target = read();
    const paced = enabled();
    untrack(() => {
      if (!paced || !target.startsWith(reveal.target)) {
        stop();
        reveal.flush(target);
        shown = target;
        return;
      }
      if (target === reveal.target) return;
      reveal.append(target, performance.now());
      request ??= requestAnimationFrame(frame);
    });
  });

  $effect(() => stop);

  return {
    get value(): string {
      return enabled() ? shown : read();
    },
  };
}
