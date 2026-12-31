<script lang="ts">
  import Markdown from '$lib/agent-threads/view/Markdown.svelte';
  import DraftCard from '../../bots/draft/DraftCard.svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { isProgram } from '$lib/agent-threads/thread';
  import { PROGRAM_ICONS } from '../../icons/program';
  import type { Message } from '../transcript.svelte';

  const { messages, program, displayProgram }: { messages: readonly Message[]; program: string; displayProgram: string } = $props();
</script>

<ol aria-label="Recent messages">
  {#each messages as message (message.sequence)}
    {#if message.role === 'bot_draft'}
      <!-- THR-295: the newest bot draft of the turn, after its reply; the card opens the form New bot. -->
      <li><DraftCard seed={message.seed} /></li>
    {:else}
      <li class:prompt={message.role === 'you'} data-reply-key={message.sequence}>
        <h2>
          {#if message.role === 'agent' && isProgram(program)}
            <CodeIcon name={PROGRAM_ICONS[program]} />
          {/if}
          {message.role === 'you' ? 'You' : message.role === 'notice' ? 'Transcript notice' : displayProgram}
        </h2>
        <Markdown text={message.text} />
      </li>
    {/if}
  {/each}
</ol>

<style>
  ol {
    display: grid;
    gap: var(--space-5);
    margin: var(--space-5) 0;
    padding: 0;
    list-style: none;
  }

  /* Keep the last line above the follow-up composer when the text is enlarged. */
  @container phone-thread (inline-size < 12rem) {
    ol { margin-block-end: var(--space-1); }
  }

  li {
    min-inline-size: 0;
    line-height: var(--leading-relaxed);
    overflow-wrap: anywhere;
  }

  li h2 { margin: 0 0 var(--space-2); font-weight: var(--weight-medium); display: flex; align-items: center; gap: var(--space-2); font-size: var(--text-md); }
  .prompt h2 { position: absolute; inline-size: 1px; block-size: 1px; overflow: hidden; clip-path: inset(50%); }
  .prompt {
    box-sizing: border-box;
    justify-self: end;
    max-inline-size: 88%;
    padding: var(--space-3) var(--space-4);
    border-radius: var(--space-5);
    background: var(--surface-raised);
  }
</style>
