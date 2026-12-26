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
    if (latest.get(element) === playback) element.style.translate = '';
  });
}

/** Call after the layout changed: the whole composer moves, so that its card starts at `top`. */
export function glide(form: HTMLElement, top: number): void {
  const now = cardTop(form);
  if (now === undefined || now === top) return;
  const box = form.getBoundingClientRect();
  play(form, new DOMRect(box.left, box.top + top - now, box.width, box.height));
}

/** Call after the lane scrolled: move the newest exchange as one so a fast reply stays below its prompt. */
export function rise(lane: HTMLElement, top: number): void {
  const exchange = [...lane.querySelectorAll<HTMLElement>('.exchange')].at(-1);
  if (exchange === undefined) return;
  const box = exchange.getBoundingClientRect();
  if (box.top < top) play(exchange, new DOMRect(box.left, top, box.width, box.height));
}
