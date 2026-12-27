<script lang="ts">
  import CodeIcon from '../../../icons/CodeIcon.svelte';
  import Bolt from '../Bolt.svelte';
  import EffortGlyph from '../EffortGlyph.svelte';
  import { shortName, type Provider, type EffortSummary } from '../catalogue';

  const { chatOnly, provider, name, summary, size, unavailable }: {
    chatOnly: boolean;
    provider: Provider | undefined;
    name: string;
    summary: EffortSummary;
    size: 'sm' | 'xs';
    unavailable: boolean;
  } = $props();
</script>

{#if chatOnly}
  <span class="compact"><CodeIcon name="sparkles" /><CodeIcon name="chevron-down" /></span>
{/if}
{#if provider !== undefined}<CodeIcon name={provider.icon} />{/if}
<span class="name">{shortName(name)}</span>
{#if summary.word !== null || summary.bars !== null || summary.bolt !== null}
  <span class="suffix" class:sm={size === 'sm'}>
    {#if summary.word !== null}<span class="word">{summary.word}</span>{:else if summary.bars !== null}<EffortGlyph bars={summary.bars} {size} />{/if}
    {#if summary.bolt !== null}<Bolt kind={summary.bolt} />{/if}
  </span>
{/if}
{#if unavailable}<span class="badge">Unavailable</span>{/if}

<style>
  .compact { display: none; }

  @container conversation (width < 15rem) or (width <= 416px) {
    .compact {
      display: inline-flex;
      align-items: center;
      gap: var(--space-1);
    }

    .compact ~ :global(svg),
    .compact ~ .name { display: none; }
  }

  .name {
    max-inline-size: var(--code-composer-picker-label-max);
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* The effort after the name: a word space closer on the wide chip, whose gap is wider than one (03 A.3.1). */
  .suffix {
    display: flex;
    flex: none;
    gap: var(--code-composer-picker-rule-gap);
    align-items: center;
  }

  .suffix.sm {
    margin-inline-start: calc(var(--code-composer-picker-frame) * -1);
  }

  .word {
    max-inline-size: var(--code-composer-picker-word-max);
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .badge {
    display: inline-flex;
    flex: none;
    align-items: center;
    block-size: var(--space-5);
    padding: 0 var(--space-1);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-sm);
    font-weight: var(--weight-medium);
    font-size: var(--code-text-meta);
    line-height: 1;
  }
</style>
