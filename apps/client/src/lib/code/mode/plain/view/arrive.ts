import { untrack } from 'svelte';
import type { Follow } from './follow.svelte';
import type { Animatable, Playback } from '$lib/motion/animate';
import { flip, type Places } from '$lib/motion/roles/flip';

const latest = new WeakMap<Animatable, Playback>();

/** The top of the card on screen, motion included; the notices beside it change sides, so the form cannot stand for it. */
export function cardTop(form: HTMLElement): number | undefined {
  return form.querySelector('.card')?.getBoundingClientRect().top;
}

/** At rest an element keeps no `translate`, which would hold the fixed menus inside it. */
function play(element: HTMLElement, from: DOMRectReadOnly): void {
  const places: Places = new Map([[element, from]]);
  const playback = flip(places);
  latest.set(element, playback);
  void playback.finished.then(() => {
    if (latest.get(element) === playback) {
      latest.delete(element);
      element.style.translate = '';
    }
  });
}

/** A fast reply can add notices while the first send still carries the composer over the transcript. */
function settleGlide(form: HTMLElement): void {
  const playback = latest.get(form);
  if (!playback) return;
  playback.stop();
  latest.delete(form);
  form.style.translate = '';
}

// A failed follow-up places its notice above the draft. Reveal it without moving focus.
export function settleNotice(form: HTMLElement, failed: boolean, follow: Follow): void {
  settleGlide(form);
  if (!failed) return;
  form.scrollTop = 0;
  untrack(() => follow.settle());
}

/** Call after the layout changed: the whole composer moves, so that its card starts at `top`. */
export function glide(form: HTMLElement, top: number): void {
  const now = cardTop(form);
  if (now === undefined || now === top) return;
  const box = form.getBoundingClientRect();
  play(form, new DOMRect(box.left, box.top + top - now, box.width, box.height));
}

/** Call after the lane scrolled: the newest message leaves the composer, whose card stood at `top`, for its place. */
export function rise(lane: HTMLElement, top: number): void {
  const bubble = [...lane.querySelectorAll<HTMLElement>('.exchange .bubble')].at(-1);
  if (bubble === undefined) return;
  const box = bubble.getBoundingClientRect();
  if (box.top < top) play(bubble, new DOMRect(box.left, top, box.width, box.height));
}

/** Only measure while the new-chat greeting is mounted. Its padding includes the gap above the card. */
export function fitGreeting(heading: HTMLElement, lane: HTMLElement | undefined): (() => void) | undefined {
  if (!lane || typeof ResizeObserver !== 'function') return;
  const measure = () => heading.toggleAttribute('data-crowded', heading.offsetHeight >= lane.clientHeight);
  const sizes = new ResizeObserver(measure);
  sizes.observe(lane);
  sizes.observe(heading);
  measure();
  return () => sizes.disconnect();
}
