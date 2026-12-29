<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import type { IconName } from '$lib/icons/icons';

  interface Props {
    text: string;
    /** The icon that leads the label, in the accent colour (UI-026). */
    icon?: IconName | undefined;
    level?: 2 | 3 | undefined;
    id?: string | undefined;
    focusable?: boolean;
  }

  const { text, icon, level, id, focusable = false }: Props = $props();
</script>

<!-- UR-7, D6. -->
<div class="label">
  {#if icon !== undefined}<span class="mark"><Icon name={icon} size="sm" /></span>{/if}
  {#if level === undefined}
    <span {id}>{text}</span>
  {:else}
    <svelte:element this={`h${String(level)}`} {id} tabindex={focusable ? -1 : undefined}>{text}</svelte:element>
  {/if}
</div>

<style>
  .label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-inline-size: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
  }

  .mark {
    display: inline-grid;
    place-items: center;
    flex: none;
    inline-size: var(--space-6);
    block-size: var(--space-6);
    border-radius: var(--radius-pill);
    background: var(--accent-tint);
    color: var(--accent);
  }

  h2,
  h3 {
    margin: 0;
    font: inherit;
    color: inherit;
  }

  h2:focus-visible,
  h3:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
    border-radius: var(--radius-sm);
  }
</style>
