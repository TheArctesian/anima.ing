<script lang="ts">
  import { tick, type Snippet } from 'svelte';
  import { animate, type Animatable } from '$lib/motion/animate';
  import { tweenMotion } from '$lib/motion/options';
  import { motionPreference } from '$lib/motion/preference';
  import { flip, measure, type Places } from '$lib/motion/roles/flip';
  import CodeIcon from '../../../icons/CodeIcon.svelte';

  const { label, compact, children }: { label: string; compact?: string; children: Snippet } = $props();
  const preference = motionPreference();

  let root = $state<HTMLElement>();
  let region = $state<HTMLElement>();
  let open = $state(false);
  /** Where the content stood when it began to fade out; `details` stays open until the fade ends. */
  let leaving = $state<{ top: number; left: number; width: number }>();

  const fade = () => tweenMotion('base', 'enter', preference.reduced);

  function scrolls(node: Element): boolean {
    return ['auto', 'scroll'].includes(getComputedStyle(node).overflowY);
  }

  /** All that the change can move: this line, what follows it, and the same for each box around it in the scroller. */
  function around(): Animatable[] {
    const found: Animatable[] = [];
    for (let node = root ?? null; node && node !== document.body && !scrolls(node); node = node.parentElement) {
      for (let next: Element | null = node; next; next = next.nextElementSibling) {
        if (next instanceof HTMLElement) found.push(next);
      }
    }
    return found;
  }

  function samePlace(element: Animatable, before: DOMRectReadOnly): boolean {
    const after = element.getBoundingClientRect();
    return after.top === before.top && after.left === before.left;
  }

  /** What moved springs to its new place. An element that stood still inside a moved one must play too, to stay. */
  function settle(first: Places): void {
    const changed = [...first].filter(([element, before]) => !samePlace(element, before)).map(([element]) => element);
    const moving = new Map([...first].filter(([element]) => changed.some((outer) => outer.contains(element))));
    void flip(moving, { spring: 'default', preference }).finished.then(() => {
      // Even a zero `translate` would hold the fixed menus inside an element, so it goes at the end.
      for (const element of moving.keys()) if (element.style.translate === '0px 0px') element.style.translate = '';
    });
  }

  /** As Disclosure (5.7.3): the content fades and what is around moves by FLIP; no height animates (MOT-006). */
  async function toggle(event: MouseEvent): Promise<void> {
    event.preventDefault();
    const content = region;
    if (!content) return;
    const first = measure(around());
    // The expanded timing wraps below the newly visible model. Move them together with their
    // parent instead of sliding the wider summary across the model from its compact position.
    if (compact && root) first.delete(root);
    if (open && !leaving) {
      leaving = { top: content.offsetTop, left: content.offsetLeft, width: content.offsetWidth };
      await tick();
      settle(first);
      await animate(content, { opacity: 0 }, fade()).finished;
      // A click during the fade opened it again.
      if (!leaving) return;
      open = false;
      leaving = undefined;
      await tick();
      animate(content, { opacity: 1 }, { type: 'instant' });
      return;
    }
    if (!open) animate(content, { opacity: 0 }, { type: 'instant' });
    open = true;
    leaving = undefined;
    await tick();
    settle(first);
    void animate(content, { opacity: 1 }, fade());
  }
</script>

<!-- A quiet line that opens more under it: our chevron after the words, in place of the browser's triangle. -->
<details bind:open bind:this={root} class:leaving>
  <summary onclick={toggle}>
    {#if compact}<span class="short">{compact}</span><span class="full">{label}</span>{:else}{label}{/if}
    <CodeIcon name="chevron-right" />
  </summary>
  <div class="region" inert={leaving !== undefined} bind:this={region}
    style:top={leaving && `${String(leaving.top)}px`} style:left={leaving && `${String(leaving.left)}px`} style:width={leaving && `${String(leaving.width)}px`}>
    {@render children()}
  </div>
</details>

<style>
  /* The content that fades out of the layout must not set the extent of the scroller. */
  details {
    position: relative;
    contain: layout;
  }

  summary {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    border-radius: var(--radius-sm);
    list-style: none;
    cursor: pointer;
  }

  .short { display: none; }

  @container conversation (height < 32rem) {
    details:not([open]) .short { display: inline; }
    details:not([open]) .full { display: none; }
  }

  summary::-webkit-details-marker { display: none; }
  summary:hover { color: var(--text); }

  summary:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  summary :global(.code-icon) {
    inline-size: var(--code-icon-small);
    block-size: var(--code-icon-small);
    transition: rotate var(--duration-fast) var(--ease-enter);
  }

  details[open]:not(.leaving) > summary :global(.code-icon) { rotate: 90deg; }

  .leaving > .region { position: absolute; }
</style>
