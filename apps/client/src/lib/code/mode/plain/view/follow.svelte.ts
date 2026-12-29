import { tick } from 'svelte';
import type { Attachment } from 'svelte/attachments';
import { glideToEnd } from './glide';

/** Within this distance the reader is at the end, and the thread stays there while a reply grows. */
const NEAR_PX = 56;

/** Keeps a thread at its end until the reader scrolls away. */
export class Follow {
  following = $state(true);
  #lane: HTMLElement | undefined;
  #gliding = false;
  #cancel: () => void = () => undefined;

  /** `live` says that a reply runs. Its text shows a little after it arrives, so its size is followed, not its arrival. */
  constructor(private readonly live: () => boolean) {}

  readonly attach: Attachment<HTMLElement> = (lane) => {
    this.#lane = lane;
    const sizes = typeof ResizeObserver === 'function' ? new ResizeObserver(() => { this.#resized(lane); }) : undefined;
    sizes?.observe(lane);
    if (lane.firstElementChild) sizes?.observe(lane.firstElementChild);
    return () => {
      sizes?.disconnect();
      this.#cancel();
      this.#lane = undefined;
    };
  };

  readonly scrolled = (): void => {
    if (!this.#gliding && this.#lane) this.following = this.#near(this.#lane);
  };

  /** After the next change of the page; a glide follows the end by itself. */
  stay(): void {
    void tick().then(() => { this.#toEnd(); });
  }

  /** A failed follow-up removes its bubble. Discard any scroll velocity from the old transcript height. */
  settle(): void {
    if (!this.following) return;
    if (this.#gliding) {
      this.#cancel();
      this.#gliding = false;
    }
    this.#toEnd();
  }

  /** The reader asked for the end. */
  readonly glide = (): void => {
    const lane = this.#lane;
    if (lane === undefined) return;
    this.#cancel();
    this.following = true;
    this.#gliding = true;
    this.#cancel = glideToEnd(lane, () => {
      this.#gliding = false;
      this.following = this.#near(lane);
    });
  };

  /** What the reader opens at the end must show too, so a thread at rest glides to its new end. */
  #resized(lane: HTMLElement): void {
    // A hidden thread has no size: the reader did not move.
    if (this.#gliding || lane.clientHeight === 0) return;
    const below = lane.scrollHeight - lane.scrollTop - lane.clientHeight;
    // A thread can become so short that no scroll event tells that nothing is below.
    if (below <= 1) this.following = true;
    else if (this.live()) this.#toEnd();
    else if (this.following) this.glide();
  }

  #near(lane: HTMLElement): boolean {
    return lane.scrollHeight - lane.scrollTop - lane.clientHeight <= NEAR_PX;
  }

  #toEnd(): void {
    if (this.#lane && this.following && !this.#gliding) this.#lane.scrollTop = this.#lane.scrollHeight;
  }
}
