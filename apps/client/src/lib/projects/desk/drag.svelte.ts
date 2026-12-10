import type { Attachment } from 'svelte/attachments';
import { animate } from '$lib/motion/animate';
import { springMotion } from '$lib/motion/options';
import { motionPreference, type MotionPreference } from '$lib/motion/preference';
import { targetOf, type DropTarget } from './drop';

/** A mouse or a pen starts the drag when it moves this far; a finger holds still for LONG_PRESS_MS (PRO-073). */
const START_PX = 6;
const LONG_PRESS_MS = 450;
/** A project held this long over a closed folder opens it. */
export const HOLD_MS = 700;
const LIFT_SCALE = 1.08;

export interface DragEnds {
  /** Sends the change of the drop; false when nothing moved, so the project glides back to its place. */
  drop(project: string, from: string | null, target: DropTarget | null): Promise<boolean>;
  /** A dragged project rests over a folder. */
  hold(folder: string): void;
}

interface Grab {
  readonly project: string;
  readonly from: string | null;
  readonly element: HTMLElement;
  readonly x: number;
  readonly y: number;
  readonly touch: boolean;
  readonly pointer: number;
  timer?: ReturnType<typeof setTimeout>;
}

interface Lifted {
  readonly ghost: HTMLElement;
  readonly home: DOMRect;
  readonly dx: number;
  readonly dy: number;
}

/** Drag of a project box with the pointer, as on iOS (PRO-073): a copy follows the pointer, the box stays in its place. */
export class ProjectDrag {
  /** The project being dragged. */
  dragging = $state<string | null>(null);
  /** The drop target under the pointer. */
  over = $state<DropTarget | null>(null);
  #grab: Grab | null = null;
  #lifted: Lifted | null = null;
  /** A drop waits for the hub, or a box glides home: no new drag starts until it ends. */
  #settling: Lifted | null = null;
  #hold: ReturnType<typeof setTimeout> | undefined;
  #listening = new AbortController();

  constructor(
    private readonly ends: DragEnds,
    private readonly pointAt: (x: number, y: number) => Iterable<Element> = (x, y) => document.elementsFromPoint(x, y),
    private readonly preference: MotionPreference = motionPreference(),
  ) {}

  /** Makes the box of `project`, now in group `from`, a thing to drag. */
  handle(project: string, from: string | null): Attachment<HTMLElement> {
    return (element) => {
      const down = (event: PointerEvent) => {
        if (event.button !== 0 || this.#grab !== null || this.#settling !== null) return;
        this.#start({ project, from, element, x: event.clientX, y: event.clientY, touch: event.pointerType === 'touch', pointer: event.pointerId });
      };
      element.addEventListener('pointerdown', down);
      return () => element.removeEventListener('pointerdown', down);
    };
  }

  #start(grab: Grab): void {
    this.#grab = grab;
    if (grab.touch) grab.timer = setTimeout(() => this.#lift(grab.x, grab.y), LONG_PRESS_MS);
    this.#listening = new AbortController();
    const options = { signal: this.#listening.signal };
    // Only the pointer that grabbed the box moves it: a second finger or a different button changes nothing.
    const own = (event: PointerEvent) => event.pointerId === grab.pointer;
    window.addEventListener('pointermove', (event) => own(event) && this.#move(event), options);
    window.addEventListener('pointerup', (event) => own(event) && void this.#up(event), options);
    window.addEventListener('pointercancel', (event) => own(event) && this.#cancel(), options);
    window.addEventListener('keydown', (event) => event.key === 'Escape' && this.#cancel(), options);
    // A lifted finger must not scroll the page, and a long press must not open the menu of the system (PRO-073).
    window.addEventListener('touchmove', (event) => this.#lifted !== null && event.preventDefault(), { ...options, passive: false });
    window.addEventListener('contextmenu', (event) => grab.touch && event.preventDefault(), options);
  }

  #move(event: PointerEvent): void {
    const grab = this.#grab;
    if (grab === null) return;
    if (this.#lifted === null) {
      const far = Math.hypot(event.clientX - grab.x, event.clientY - grab.y) > START_PX;
      if (far && grab.touch) this.#cancel();
      else if (far) this.#lift(event.clientX, event.clientY);
      return;
    }
    event.preventDefault();
    this.#follow(event.clientX, event.clientY);
  }

  #lift(x: number, y: number): void {
    const grab = this.#grab;
    if (grab === null) return;
    const home = grab.element.getBoundingClientRect();
    const ghost = grab.element.cloneNode(true) as HTMLElement;
    ghost.classList.add('drag-ghost');
    Object.assign(ghost.style, { position: 'fixed', left: `${String(home.left)}px`, top: `${String(home.top)}px`, inlineSize: `${String(home.width)}px`, margin: '0', pointerEvents: 'none' });
    ghost.setAttribute('aria-hidden', 'true');
    document.body.append(ghost);
    animate(ghost, { scale: LIFT_SCALE }, springMotion('snappy', this.preference.reduced));
    this.#lifted = { ghost, home, dx: grab.x - home.left, dy: grab.y - home.top };
    this.dragging = grab.project;
    this.#follow(x, y);
  }

  #follow(x: number, y: number): void {
    const lifted = this.#lifted;
    if (lifted === null) return;
    lifted.ghost.style.left = `${String(x - lifted.dx)}px`;
    lifted.ghost.style.top = `${String(y - lifted.dy)}px`;
    const over = targetOf(this.pointAt(x, y));
    const folder = over?.kind === 'folder' ? over.id : null;
    const was = this.over?.kind === 'folder' ? this.over.id : null;
    this.over = over;
    if (folder === was) return;
    clearTimeout(this.#hold);
    if (folder !== null) this.#hold = setTimeout(() => this.ends.hold(folder), HOLD_MS);
  }

  async #up(event: PointerEvent): Promise<void> {
    const grab = this.#grab;
    const lifted = this.#lifted;
    this.#stop();
    if (grab === null || lifted === null) return;
    swallowClick();
    this.#settling = lifted;
    const target = targetOf(this.pointAt(event.clientX, event.clientY));
    const moved = await this.ends.drop(grab.project, grab.from, target);
    if (this.#settling !== lifted) return;
    if (moved) lifted.ghost.remove();
    else await this.#glideHome(lifted);
    this.#settled(lifted);
  }

  #cancel(): void {
    const lifted = this.#lifted;
    this.#stop();
    if (lifted === null) return;
    this.#settling = lifted;
    void this.#glideHome(lifted).then(() => this.#settled(lifted));
  }

  #settled(lifted: Lifted): void {
    if (this.#settling !== lifted) return;
    this.#settling = null;
    this.dragging = null;
  }

  /** Ends any drag at once, with no change: the screen that holds the boxes is gone. */
  destroy(): void {
    const lifted = this.#lifted ?? this.#settling;
    this.#stop();
    this.#settling = null;
    lifted?.ghost.remove();
    this.dragging = null;
  }

  #stop(): void {
    if (this.#grab?.timer !== undefined) clearTimeout(this.#grab.timer);
    clearTimeout(this.#hold);
    this.#listening.abort();
    this.#grab = null;
    this.#lifted = null;
    this.over = null;
  }

  async #glideHome({ ghost, home }: Lifted): Promise<void> {
    const now = ghost.getBoundingClientRect();
    const motion = springMotion('move', this.preference.reduced);
    if (ghost.isConnected) await animate(ghost, { translate: { x: home.left - now.left, y: home.top - now.top }, scale: 1 }, motion).finished;
    ghost.remove();
  }
}

/** The click that ends a drag must not open the project. */
function swallowClick(): void {
  const stop = (event: Event) => {
    event.preventDefault();
    event.stopPropagation();
  };
  window.addEventListener('click', stop, { capture: true, once: true });
  setTimeout(() => window.removeEventListener('click', stop, { capture: true }), 0);
}
