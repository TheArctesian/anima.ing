<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import type { IconName } from '$lib/icons/icons';
  import { press } from '$lib/motion/roles/press';

  interface Props {
    icon: IconName;
    title: string;
    detail?: string;
    /** It waits for its own work. */
    busy?: boolean;
    /** It waits for the work of a different choice. */
    blocked?: boolean;
    onpick: () => void;
  }

  const { icon, title, detail, busy = false, blocked = false, onpick }: Props = $props();
  const id = $props.id();
</script>

<!-- One way to add a device. A blocked choice keeps its focus, so it is not `disabled`. -->
<button
  type="button"
  tabindex="0"
  aria-labelledby="{id}-title"
  aria-describedby={detail === undefined ? undefined : `${id}-detail`}
  aria-busy={busy}
  aria-disabled={busy || blocked}
  onclick={() => { if (!busy && !blocked) onpick(); }}
  {@attach press()}
>
  <span class="mark"><Icon name={icon} /></span>
  <span class="words">
    <span id="{id}-title">{title}</span>
    {#if detail !== undefined}<small id="{id}-detail">{detail}</small>{/if}
  </span>
</button>

<style>
  button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    inline-size: 100%;
    min-inline-size: 0;
    min-block-size: var(--space-12);
    padding: var(--space-2) var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-control);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
    transition: background-color var(--duration-fast) var(--ease-enter), border-color var(--duration-fast) var(--ease-enter);
  }

  button:hover:not([aria-disabled='true']) {
    border-color: var(--accent);
    background: var(--surface-hover);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  button[aria-disabled='true'] {
    opacity: var(--opacity-disabled);
    cursor: not-allowed;
  }

  .mark {
    display: grid;
    flex: none;
    color: var(--accent);
  }

  .words {
    display: grid;
    min-inline-size: 0;
    overflow-wrap: anywhere;
    line-height: var(--leading-tight);
  }

  small {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
