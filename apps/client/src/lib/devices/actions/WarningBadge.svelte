<script lang="ts">
  import type { AccessWarning } from '$lib/devices/api';
  import Icon from '$lib/icons/Icon.svelte';
  import HelpTip from '$lib/overlay/helptip/HelpTip.svelte';
  import { raisedWarnings, WARNING_MEANING, warningLines, warningName } from './actions';

  interface Props {
    warnings: readonly AccessWarning[];
  }

  const { warnings }: Props = $props();

  const raised = $derived(raisedWarnings(warnings));
</script>

<!--
  The badge opens its own tip on hover, focus or a click: what Warning means, then each warning in words (RA-020). Its
  spoken name is the word, the meaning and each warning, so a screen reader hears all of it without opening the tip,
  which comes and goes with its content and is not reliably announced. Below bp-compact
  only the icon shows (UI-003); the word and the icon say it, not the colour alone.
-->
{#if raised.length > 0}
  <HelpTip label={warningName(raised)}>
    {#snippet face()}
      <span class="badge"><Icon name="carbon:warning-alt" size="sm" /><span class="label">Warning</span></span>
    {/snippet}
    <p>{WARNING_MEANING}</p>
    <ul>
      {#each warningLines(raised) as line (line)}<li>{line}</li>{/each}
    </ul>
  </HelpTip>
{/if}

<style>
  .badge {
    flex: none;
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    /* No pill: the warning colour on the icon and the word is enough beside the status, and it sits quietly in a row. */
    color: var(--status-warning-text);
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
    white-space: nowrap;
  }

  .badge :global(.icon) {
    color: var(--status-warning);
  }

  /* bp-compact: below 768 px (the token's maxPx is exclusive). */
  @media (max-width: 767.98px) {
    .label {
      position: absolute;
      inline-size: 1px;
      block-size: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }

    .badge {
      position: relative;
    }
  }
</style>
