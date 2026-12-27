<script lang="ts">
  import { fade } from '$lib/motion/roles/transitions';
  import type { ReplyStats } from '../../hardware/stats';
  import CopyButton from '../../../timeline/meta/CopyButton.svelte';
  import '../../../timeline/timeline.css';
  import { cloudLabel, cloudModel, modelName } from '../cloud';
  import type { Turn } from '../record';
  import Reply from '../Reply.svelte';
  import Fold from './Fold.svelte';
  import Waiting from './Waiting.svelte';

  interface Props {
    turn: Turn;
    stats?: ReplyStats | undefined;
    streaming?: boolean;
    /** What the model does now; it stands where the facts of the reply will stand. */
    waiting?: string;
  }

  const { turn, stats, streaming = false, waiting = '' }: Props = $props();
  const cloud = $derived(cloudModel(turn.model));
</script>

<!-- One message and its reply. The reply has no bubble; its model, copy button and timing are one quiet line under it.
     Both lines of controls keep their height while the reply streams, so nothing moves when they arrive. -->
<div class="exchange">
  <div class="user">
    <p class="bubble"><span class="sr-only">You: </span>{turn.prompt}</p>
    <div class="copy">
      {#if !streaming}<div transition:fade><CopyButton text={turn.prompt} /></div>{/if}
    </div>
  </div>
  <article class="answer" aria-label={'Reply from ' + modelName(turn.model)}>
    {#if turn.answer !== ''}<Reply text={turn.answer} {streaming} />{/if}
    <div class="foot">
      {#if !streaming}
        <div class="facts" transition:fade>
          <CopyButton text={turn.answer} label="Copy reply" inlineFailure />
          <span class="model">{cloud ? `${cloud.name} · ${cloudLabel(cloud)}` : turn.model}</span>
          {#if stats}
            <Fold label={stats.timing} compact="Reply details"><p>{stats.details}</p></Fold>
          {/if}
        </div>
      {:else if waiting !== ''}
        <Waiting text={waiting} />
      {/if}
    </div>
  </article>
</div>

<style>
  .exchange {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .user {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    align-items: end;
  }

  .bubble {
    max-inline-size: var(--code-timeline-bubble-max);
    margin: 0;
    padding: var(--code-timeline-bubble-pad);
    border-radius: var(--code-timeline-bubble-radius);
    background: var(--surface-raised);
    font-size: var(--code-text-body);
    line-height: var(--code-timeline-leading);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .copy {
    min-block-size: var(--space-6);
    opacity: 0;
    transition: opacity var(--duration-base) var(--ease-enter);
  }

  .user:hover .copy,
  .copy:focus-within {
    opacity: 1;
  }

  @media (hover: none) {
    .copy { opacity: 1; }
  }

  .answer { min-inline-size: 0; }

  .foot {
    min-block-size: var(--space-6);
    margin-block-start: var(--space-2);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    line-height: var(--space-6);
    overflow-wrap: anywhere;
  }

  .facts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-2);
    align-items: flex-start;
  }

  /* Keep the retry target in place when a clipboard write is refused. */
  .facts :global(.failure) { order: 0; }

  @media (any-pointer: coarse), (width < 40rem) {
    .exchange { --code-timeline-icon-slot: var(--target-min-touch); }
    .copy, .foot { min-block-size: var(--target-min-touch); }
    .facts { align-items: center; }
  }

  /* On short screens keep the answer above the editor. Opening the disclosure restores all facts. */
  @container conversation (height < 32rem) {
    .foot { margin-block-start: var(--space-1); }
    .facts:has(:global(details:not([open]))) .model { display: none; }
    .model {
      min-inline-size: 0;
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    .facts:has(:global(details[open])) .model { white-space: normal; }
  }

  .facts p { margin: 0; }

  .sr-only {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
