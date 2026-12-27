<script lang="ts">
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { VolumeGroup } from './volumes';

  const { group, machineDetail, onretry, onreview }: {
    group: VolumeGroup;
    machineDetail: boolean;
    onretry?: () => void;
    onreview?: () => void;
  } = $props();
  let machineLink = $state<HTMLAnchorElement>();
</script>

<div class="heading">
  <Icon name="carbon:bare-metal-server" />
  {#if machineDetail}
    <span class="name">{group.name}</span>
  {:else}
    <a bind:this={machineLink} class="name" href={resolve('/hosting/machines/[machine]', { machine: group.id })}>{group.name}</a>
  {/if}
  {#if group.empty}· No volumes{/if}
  <span class="summary state {group.tone}"><span class="dot" aria-hidden="true"></span>{group.state}</span>
  {#if group.status === 'ready' && !group.empty}<span class="summary">{group.summary}</span>{/if}
  {#if group.status === 'loading'}<span class="summary">Reading…</span>{/if}
  {#if group.status === 'failed' && onretry}
    <span class="retry">
      <FormButton size="sm" icon="carbon:renew" aria-label="Retry storage on {group.name}" onclick={() => { machineLink?.focus(); onretry?.(); }}>Retry storage</FormButton>
    </span>
  {/if}
  {#if onreview}
    <span class="review">
      <FormButton size="sm" icon="carbon:trash-can" aria-label="Review cleanup on {group.name}" onclick={onreview}>Review cleanup</FormButton>
    </span>
  {/if}
</div>
{#if group.status === 'failed'}<span class="summary problem" role="status">{group.problem}</span>{/if}

<style>
  .heading {
    display: flex;
    gap: var(--space-2) var(--space-3);
    flex-wrap: wrap;
    align-items: center;
  }

  .review, .retry { margin-inline-start: auto; }
  .problem { display: block; margin-block-start: var(--space-2); color: var(--status-warning-text); }
  .name { color: var(--text); font-size: var(--text-md); text-underline-offset: 0.15em; }
  .summary {
    font-weight: var(--weight-regular);
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    white-space: nowrap;
  }

  /* The dot repeats the word beside it; colour is never the only sign (MAT-005). */
  .dot {
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-unknown);
  }

  .up .dot {
    background: var(--status-up);
  }

  .down .dot {
    background: var(--status-down);
  }

  .warning .dot {
    background: var(--status-warning);
  }

  @media (max-width: 767.98px) {
    .problem { padding-block: var(--space-1); }
    .heading a {
      display: inline-block;
      min-block-size: var(--target-min-touch);
      min-inline-size: var(--target-min-touch);
      max-inline-size: 100%;
    }
  }

  @container (max-width: 24rem) {
    .review, .retry { inline-size: 100%; }
    .review :global(button), .retry :global(button) {
      inline-size: 100%;
      min-block-size: var(--target-min-touch);
      block-size: auto;
      white-space: normal;
      padding-block: var(--space-2);
    }
    .state { white-space: normal; }
  }
</style>
