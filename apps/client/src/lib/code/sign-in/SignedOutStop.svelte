<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { SignInProgram } from '$lib/agent-threads/live/wire/sign-in';
  import { LocalSignIn } from './local-sign-in.svelte';
  import { programName } from '$lib/agent-threads/thread';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import SignInChoice from './SignInChoice.svelte';
  import SignInProgress from './SignInProgress.svelte';
  import { wordsOf } from './ways';

  interface Props {
    live: Pick<LiveThreads, 'call' | 'sendAgain'>;
    /** The thread that stopped before its first prompt went. The owner makes this again for each thread. */
    thread: string;
    program: SignInProgram;
    /** Opens the thread that took its place. */
    onopen: (thread: string) => void;
    opener?: (() => LinkOpening) | undefined;
  }

  const { live, thread, program, onopen, opener }: Props = $props();
  const flow = untrack(() => new LocalSignIn((action) => live.call(action)));
  const name = $derived(programName(program));
  const ready = $derived(flow.now?.phase === 'signed_in' || flow.now?.phase === 'already_signed_in');
  const title = $derived(
    flow.open ? `Signing in to ${name}` : ready && flow.now !== null ? wordsOf(flow.now) : `${name} is not signed in on this computer.`,
  );
  let sending = $state(false);
  let problem = $state('');

  async function send(): Promise<void> {
    sending = true;
    problem = '';
    const sent = await live.sendAgain(thread);
    sending = false;
    if (sent.ok) onopen(sent.thread);
    else problem = sent.words;
  }

  untrack(() => void flow.resume(program));
  onDestroy(() => { flow.leave(); });
</script>

<!-- Stands in place of the composer of a thread that stopped because nobody is signed in (THR-358). -->
<section aria-label="Sign in to {name}">
  <div class="line">
    <p role="status">{title}</p>
    {#if ready}
      <FormButton tone="primary" busy={sending} onclick={() => void send()}>Send the prompt again</FormButton>
    {:else if !flow.open && program === 'copilot'}
      <SignInChoice {flow} {program} {opener} />
    {/if}
  </div>
  {#if problem !== ''}<div class="more"><p class="bad" role="alert">{problem}</p></div>{/if}
  {#if !ready && (flow.open || flow.now !== null || flow.problem !== null)}<div class="more"><SignInProgress {flow} {opener} /></div>{/if}
  {#if !ready && !flow.open && program === 'opencode'}<div class="more"><SignInChoice {flow} {program} {opener} /></div>{/if}
</section>

<style>
  section {
    border: var(--border-thin) solid var(--code-composer-line);
    border-radius: var(--code-composer-radius);
    background: var(--code-composer-surface);
    font-size: var(--code-text-body);
    overflow: hidden;
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    min-block-size: var(--space-12);
    padding-block: var(--space-2);
    padding-inline: var(--space-5) var(--space-2);
  }

  .line p {
    flex: 1 1 calc(var(--space-16) * 3.5);
    min-inline-size: 0;
  }

  .more {
    display: grid;
    gap: var(--space-3);
    padding: 0 var(--space-5) var(--space-4);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .bad {
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
