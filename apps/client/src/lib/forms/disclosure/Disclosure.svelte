<script lang="ts">
  import { tick, untrack, type Snippet } from 'svelte';
  import { focusableIn } from '../modal/focus';
  import Icon from '$lib/icons/Icon.svelte';
  import type { IconName } from '$lib/icons/icons';
  import { animate, type Animatable } from '$lib/motion/animate';
  import { tweenMotion } from '$lib/motion/options';
  import { motionPreference, type MotionPreference } from '$lib/motion/preference';
  import { press } from '$lib/motion/roles/press';
  import { flip, measure, type Places } from '$lib/motion/roles/flip';

  interface Props {
    label: string;
    /** Always show the same controls on wider screens without remounting them. */
    inline?: boolean;
    /** Set from outside, it shows the content at once; only the operator's click animates. */
    open?: boolean;
    preference?: MotionPreference;
    level?: 2 | 3 | 4 | 5 | 6;
    icon?: IconName;
    children: Snippet;
  }

  let { label, inline = false, open = $bindable(false), preference = motionPreference(), level, icon, children }: Props = $props();
  const id = $props.id();

  let button: HTMLButtonElement | undefined = $state();
  let root: HTMLElement | undefined = $state();
  let region: HTMLElement | undefined = $state();
  /** The content is in the document while it is open and while it fades out. */
  let present = $state(untrack(() => open));
  let leaving = $state(false);

  $effect.pre(() => {
    // The phone trigger disappears when the controls move inline. Keep the keyboard at those controls.
    if (inline && button === document.activeElement) {
      void tick().then(() => {
        if (inline && region && document.activeElement === document.body) focusableIn(region)[0]?.focus();
      });
    }
    if (!inline && region?.contains(document.activeElement)) {
      open = true;
      present = true;
    }
  });

  $effect(() => {
    if (open && !present) present = true;
    if (!open && present && !leaving) present = false;
  });

  const fade = () => tweenMotion('base', 'enter', preference.reduced);

  function followers(node: Element): Animatable[] {
    const found: Animatable[] = [];
    for (let next = node.nextElementSibling; next; next = next.nextElementSibling) {
      if (next instanceof HTMLElement) found.push(next);
    }
    return found;
  }

  function scrolls(node: Element): boolean {
    return ['auto', 'scroll'].includes(getComputedStyle(node).overflowY);
  }

  function below(): Animatable[] {
    const found: Animatable[] = [];
    for (let node: HTMLElement | null = root ?? null; node && node !== document.body && !scrolls(node); node = node.parentElement) {
      found.push(...followers(node));
    }
    return found;
  }

  function scroller(): HTMLElement | null {
    for (let node = root?.parentElement ?? null; node && node !== document.body; node = node.parentElement) {
      if (scrolls(node)) return node;
    }
    return null;
  }

  /** A shorter container moves its scroll position back and its children with it; measured, they spring instead of step. */
  function scrollerChildren(): Animatable[] {
    return [...(scroller()?.children ?? [])].filter((child) => child instanceof HTMLElement);
  }

  /**
   * An element inside a moved one needs its own `translate`, or the container's carries it away; the others get
   * none, which would make a container the containing block of its fixed children.
   */
  function moved(first: Places): Places {
    const changed = new Set(
      [...first]
        .filter(([element, before]) => {
          const after = element.getBoundingClientRect();
          return after.top !== before.top || after.left !== before.left;
        })
        .map(([element]) => element),
    );
    const carried = (element: Animatable) => [...changed].some((outer) => outer !== element && outer.contains(element));
    return new Map([...first].filter(([element]) => changed.has(element) || carried(element)));
  }

  /** Disclosure (5.7.3): the content fades and what lies below moves by FLIP, not by animating a height (MOT-006). */
  async function toggle(): Promise<void> {
    const first = measure([...below(), ...scrollerChildren()]);
    if (open) {
      open = false;
      leaving = true;
      if (region) region.style.top = `${String(region.offsetTop)}px`;
      await tick();
      flip(moved(first), { spring: 'default', preference });
      if (region) await animate(region, { opacity: 0 }, fade()).finished;
      // A reopen from outside did not run the open path, so the fade is undone here.
      leaving = false;
      const held = measure(scrollerChildren());
      present = false;
      await tick();
      flip(moved(held), { spring: 'default', preference });
      if (open && region) {
        region.style.top = '';
        animate(region, { opacity: 1 }, { type: 'instant' });
      }
      return;
    }
    open = true;
    leaving = false;
    present = true;
    await tick();
    flip(moved(first), { spring: 'default', preference });
    if (region) {
      animate(region, { opacity: 0 }, { type: 'instant' });
      void animate(region, { opacity: 1 }, fade());
    }
  }
</script>

{#snippet trigger()}
  <button
    type="button"
    bind:this={button}
    aria-expanded={open}
    aria-controls={id}
    onclick={toggle}
    {@attach press(preference)}
  >
    {#if icon !== undefined}
      <span class="mark"><Icon name={icon} /></span>
    {/if}
    <span class="label">{label}</span>
    <span class="chevron"><Icon name={open ? 'carbon:chevron-down' : 'carbon:chevron-right'} size="sm" /></span>
  </button>
{/snippet}

<div class="disclosure" class:inline bind:this={root}>
  {#if !inline}
    {#if level === undefined}
      {@render trigger()}
    {:else}
      <svelte:element this={`h${String(level)}`} class="heading">{@render trigger()}</svelte:element>
    {/if}
  {/if}
  <div {id} class="region" class:leaving={leaving && !inline} hidden={!inline && !present} inert={leaving && !inline} bind:this={region}>
    {@render children()}
  </div>
</div>

<style>
  /* The fading content must not set a scroll container's extent, or the FLIP's own translate shortens it again. */
  .disclosure {
    position: relative;
    contain: layout;
  }

  .inline, .inline .region { display: contents; }

  .heading {
    margin: 0;
    font: inherit;
  }

  button {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    inline-size: 100%;
    min-block-size: var(--space-10);
    padding: 0 var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    font-weight: var(--weight-medium);
    text-align: start;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  .mark {
    display: inline-flex;
    color: var(--accent);
  }

  .label {
    flex: 1;
  }

  .chevron {
    display: inline-flex;
    color: var(--text-secondary);
  }

  button:hover {
    background: var(--surface-hover);
  }

  button:active {
    transition-duration: var(--duration-press);
    background: var(--accent-tint);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  .region {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding-block: var(--space-4) var(--space-2);
  }

  .region[hidden] {
    display: none;
  }

  /* Out of the layout while it fades, so what is below moves at once and the FLIP has no end snap. */
  .leaving {
    position: absolute;
    inset-inline: 0;
  }
</style>
