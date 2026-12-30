<script lang="ts">
  import type { Snippet } from 'svelte';
  import { focusSibling } from './stack';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import { fade } from '$lib/motion/roles/transitions';

  const icons = {
    success: 'carbon:checkmark',
    warning: 'carbon:warning-alt',
    update: 'carbon:download',
    error: 'carbon:warning-alt',
    info: 'carbon:information',
  } as const;

  interface Props {
    title: string | null;
    tone?: keyof typeof icons;
    children?: Snippet;
    action?: { label: string; run: () => void | Promise<void> } | undefined;
    problem?: string | null;
    dismiss: () => void;
  }

  const { title, tone = 'info', children, action, problem, dismiss }: Props = $props();
  const id = $props.id();
  let pending = $state(false);

  let keyboardAction = $state<HTMLButtonElement>();

  // An asynchronous action can remove its own card. Preserve keyboard focus
  // only when the person is still on that action as the notice disappears.
  $effect.pre(() => {
    if (title === null && keyboardAction) {
      focusSibling(keyboardAction);
      keyboardAction = undefined;
    }
  });

  async function activate(event: MouseEvent & { currentTarget: HTMLButtonElement }) {
    if (pending || !action) return;
    keyboardAction = event.detail === 0 ? event.currentTarget : undefined;
    pending = true;
    try {
      await action.run();
    } finally {
      pending = false;
    }
  }

  // Native focus scrolling can reveal only the close button of a tall card.
  function revealNotice(button: HTMLButtonElement) {
    if (button.matches(':active')) return;
    const card = button.closest('.toast');
    const viewport = button.closest('.window');
    const title = card?.querySelector('p');
    if (!viewport || !title || !card) return;
    const bounds = viewport.getBoundingClientRect();
    const heading = title.getBoundingClientRect();
    if (heading.bottom > bounds.bottom || heading.top < bounds.top) {
      viewport.scrollTop += card.getBoundingClientRect().top - bounds.top;
    }
  }

  function close(event: KeyboardEvent | MouseEvent) {
    const button = event.currentTarget;
    if (button instanceof HTMLElement && (event instanceof KeyboardEvent || event.detail === 0)) {
      focusSibling(button);
    }
    dismiss();
  }

  function escape(event: KeyboardEvent) {
    if (event.key !== 'Escape' || event.isComposing || event.repeat) return;
    event.stopPropagation();
    event.preventDefault();
    close(event);
  }
</script>

<!-- Keep the announcement region in the document while its notice is absent. -->
<div role="status" aria-atomic="true">
  {#if title !== null}
    <div class="toast" data-tone={problem ? 'error' : tone} transition:fade>
      <span class="symbol"><Icon name={icons[problem ? 'error' : tone]} size="md" /></span>
      <div class="body">
        <p {id}>{title}</p>
        {@render children?.()}
        {#if problem}<p class="problem">{problem}</p>{/if}
        {#if action}
          <button type="button" class="action" aria-disabled={pending} onclick={activate} onkeydown={escape} {@attach press()}>
            {action.label}
            <Icon name="carbon:arrow-right" size="sm" />
          </button>
        {/if}
      </div>
      <button type="button" class="close" aria-label="Close" aria-describedby={id} title="Close" onfocus={(event) => revealNotice(event.currentTarget)} onclick={close} onkeydown={escape} {@attach press()}>
        <Icon name="carbon:close" />
      </button>
    </div>
  {/if}
</div>

<style>
  .toast {
    pointer-events: auto;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: start;
    gap: var(--space-3);
    position: relative;
    padding: var(--space-3) var(--space-4);
    font-family: var(--font-ui);
    font-size: var(--text-md);
    line-height: var(--leading-normal);
    color: var(--text);
  }

  .symbol {
    display: grid;
    place-items: center;
    inline-size: var(--space-8);
    block-size: var(--space-8);
    border-radius: var(--radius-pill);
    background: var(--notice-rule);
    color: var(--text-secondary);
  }

  [role="status"]:has(~ :global([role="status"] .toast)) .toast::after {
    content: '';
    position: absolute;
    inset-inline: var(--space-4);
    inset-block-end: calc(-1 * var(--space-1));
    block-size: var(--border-thin);
    background: var(--notice-rule);
  }

  [data-tone='success'] .symbol {
    background: var(--status-up-tint);
    color: var(--status-up-text);
  }

  [data-tone='warning'] .symbol {
    background: var(--status-degraded-tint);
    color: var(--status-degraded-text);
  }

  [data-tone='error'] .symbol {
    background: var(--status-down-tint);
    color: var(--status-down-text);
  }

  .problem { color: var(--status-down-text); }

  .body {
    display: grid;
    justify-items: start;
    overflow-wrap: anywhere;
    text-wrap: pretty;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  p { margin: 0; }

  p:first-child {
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
    color: var(--text);
    line-height: var(--space-6);
  }

  p:first-child:not(:last-child) {
    margin-block-end: var(--space-1);
  }

  button {
    display: grid;
    place-items: center;
    box-sizing: border-box;
    min-block-size: var(--space-8);
    border-radius: var(--radius-md);
    font: inherit;
    font-size: var(--text-md);
    transition: background-color var(--duration-fast) var(--ease-enter), color var(--duration-fast) var(--ease-enter);
  }

  .close {
    inline-size: var(--space-8);
    margin: calc(-1 * var(--space-1));
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-tertiary);
  }

  .action {
    display: inline-flex;
    gap: var(--space-2);
    margin-inline-start: calc(-1 * var(--space-2));
    margin-block-end: calc(-1 * var(--space-1));
    padding: 0 var(--space-2);
    border: 0;
    background: none;
    color: var(--text);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  @media (hover: hover) {
    .toast:hover .close { color: var(--text-secondary); }
  }

  button:hover, .toast .close:is(:hover, :focus-visible) {
    color: var(--text);
    background: var(--notice-rule);
  }
  button[aria-disabled='true'] { cursor: progress; }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  @media (pointer: coarse), (max-width: 767.98px) {
    button { min-block-size: var(--target-min-touch); }
    .close {
      inline-size: var(--target-min-touch);
      margin: calc(-1 * var(--space-2));
    }
  }

  /* With enlarged text, reserve the side columns only alongside the title. */
  [role="status"] { container: notice / inline-size; }

  @container notice (width < 16rem) {
    .toast { padding-block: var(--space-2); }
    .symbol { grid-area: 1 / 1; }
    .close { grid-area: 1 / 3; }
    .body { grid-area: 1 / 1 / 2 / -1; }

    p:first-child {
      padding-inline: calc(var(--space-8) + var(--space-2)) var(--target-min-touch);
      min-block-size: var(--space-8);
    }
  }

  @container notice (width < 11rem) {
    .symbol { display: none; }
    p:first-child { padding-inline-start: 0; }
  }
</style>
