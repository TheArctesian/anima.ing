<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import FormButton from '$lib/forms/FormButton.svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import type { BotsState } from '../bots.svelte';
  import { botsState } from '../context';
  import { cardWords } from './card';
  import type { BotSeed } from './draft';

  /** `bots`: the bots of the page, from its context unless the parent gives them; none on a page with no hub. */
  const { seed, bots = botsState() }: { seed: BotSeed; bots?: BotsState | undefined } = $props();
  const words = $derived(cardWords(seed, programName));
</script>

<!--
  THR-295: the draft of a bot that the agent gave with anima_bot_draft. It makes nothing: "Review in New bot" opens the
  form with the draft in it, and the person makes the bot there. The text is the program's, drawn as text.
-->
<div class="draft" role="group" aria-label="Bot draft">
  <span class="mark"><CodeIcon name="bot" /></span>
  <div class="words">
    <p class="name">{words.title}</p>
    {#if words.does !== null}<p class="does">{words.does}</p>{/if}
    {#if words.facts !== ''}<p class="quiet">{words.facts}</p>{/if}
    {#if words.missing !== null}<p class="quiet">{words.missing}</p>{/if}
  </div>
  {#if bots === undefined}
    <p class="quiet end">Sign in to a hub to make this bot.</p>
  {:else}
    <span class="end"><FormButton size="sm" tone="primary" onclick={() => { bots.review(seed); }}>Review in New bot</FormButton></span>
  {/if}
</div>

<style>
  /* The canvas colour and the hairline of the timeline, as the details card: no second grey and no shadow. */
  .draft {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    margin-block-end: var(--code-timeline-row-gap);
    padding: var(--space-3);
    border: var(--border-thin) solid var(--code-line);
    border-radius: var(--radius-lg);
    background: var(--surface-base);
    color: var(--text);
  }

  .mark {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    inline-size: var(--code-timeline-icon-slot);
    block-size: var(--code-timeline-line);
    color: var(--text-secondary);
  }

  .words {
    display: grid;
    flex: 1;
    gap: 2px;
    min-inline-size: 0;
  }

  p {
    margin: 0;
  }

  .name {
    font-size: var(--code-text-body);
    font-weight: 500;
    overflow-wrap: anywhere;
  }

  .does {
    overflow: hidden;
    font-size: var(--code-text-small);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .quiet {
    color: var(--text-secondary);
    font-size: var(--code-text-small);
  }

  .end {
    flex: none;
    align-self: center;
  }
</style>
