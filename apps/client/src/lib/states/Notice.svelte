<script lang="ts">
  import StateMark from './StateMark.svelte';
  import type { IconName } from '$lib/icons/icons';
  import { noticeRole, type NoticeTone } from './notice';

  interface Props {
    tone: NoticeTone;
    title: string;
    line?: string;
  }

  const { tone, title, line }: Props = $props();

  const ICONS: Record<NoticeTone, IconName> = {
    info: 'carbon:information',
    success: 'carbon:checkmark-outline',
    warning: 'carbon:warning-alt',
    error: 'carbon:close-filled',
  };
</script>

<div class="notice {tone}" role={noticeRole(tone)}>
  <span class="mark"><StateMark icon={ICONS[tone]} {tone} compact /></span>
  <p class="title">{title}</p>
  {#if line !== undefined}<p class="line">{line}</p>{/if}
</div>

<style>
  .notice {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    column-gap: var(--space-3);
    row-gap: var(--space-1);
    padding: var(--space-3);
    border-radius: var(--radius-panel);
    border: var(--border-thin) solid var(--border-subtle);
    background: var(--surface-raised);
    color: var(--text);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
  }

  .notice:has(.line) .mark { grid-row: span 2; align-self: start; }

  .mark {
    display: inline-flex;
    align-items: center;
    grid-row: 1;
  }

  p {
    margin: 0;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .title {
    align-self: center;
    font-weight: var(--weight-medium);
  }

  .line {
    grid-column: 2;
    color: var(--text-secondary);
  }
</style>
