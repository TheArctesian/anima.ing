<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import { fade } from '$lib/motion/roles/transitions';

  const icons = {
    success: 'carbon:checkmark-outline',
    warning: 'carbon:warning-alt',
    update: 'carbon:download',
    error: 'carbon:warning-alt',
    info: 'carbon:information',
  } as const;

  interface Props {
    title: string | null;
    tone?: keyof typeof icons;
    children?: Snippet;
    action?: { label: string; run: () => void | Promise<void> };
    problem?: string | null;
    dismiss: () => void;
  }

  const { title, tone = 'info', children, action, problem, dismiss }: Props = $props();
  const id = $props.id();
  let pending = $state(false);

  async function activate() {
    if (pending || !action) return;
    pending = true;
    try {
      await action.run();
    } finally {
      pending = false;
    }
  }

  function escape(event: KeyboardEvent) {
    if (event.key !== 'Escape' || event.isComposing || event.repeat) return;
    event.stopPropagation();
    event.preventDefault();
    dismiss();
  }
</script>

<!-- Keep the announcement region in the document while its notice is absent. -->
<div role="status" aria-atomic="true">
  {#if title !== null}
    <div class="toast" data-tone={problem ? 'error' : tone} transition:fade>
      <span class="symbol"><Icon name={icons[problem ? 'error' : tone]} size="lg" /></span>
      <div class="body">
        <p {id}>{title}</p>
        {@render children?.()}
        {#if problem}<p class="problem">{problem}</p>{/if}
        {#if action}
          <button type="button" class="action" aria-disabled={pending} onclick={activate} onkeydown={escape} {@attach press()}>
            {action.label}
          </button>
        {/if}
      </div>
      <button type="button" class="close" aria-label="Close" aria-describedby={id} title="Close" onclick={dismiss} onkeydown={escape} {@attach press()}>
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
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-lg);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-2);
    font-family: var(--font-ui);
    font-size: var(--text-md);
    line-height: var(--leading-normal);
    color: var(--text);
  }

  .symbol {
    display: grid;
    place-items: center;
    block-size: var(--space-6);
    color: var(--accent);
  }

  [data-tone='success'] .symbol { color: var(--status-up-text); }
  [data-tone='warning'] .symbol { color: var(--status-warning-text); }
  [data-tone='error'] .symbol, .problem { color: var(--status-down-text); }

  .body {
    display: grid;
    gap: var(--space-1);
    justify-items: start;
    overflow-wrap: anywhere;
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

  button {
    display: grid;
    place-items: center;
    box-sizing: border-box;
    min-block-size: var(--space-8);
    border-radius: var(--radius-md);
    font: inherit;
    font-size: var(--text-md);
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  .close {
    inline-size: var(--space-8);
    margin: calc(-1 * var(--space-1));
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-secondary);
  }

  .action {
    margin-block-start: var(--space-2);
    padding: var(--space-1) var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    background: var(--surface-raised);
    color: var(--text);
  }

  button:hover { background: var(--surface-hover); }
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
</style>
