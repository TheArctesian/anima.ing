<script lang="ts">
  import { onDestroy } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { backEnded, backMessage, type BackCalls, type BackStatus } from './api';

  interface Props {
    calls: BackCalls;
    applicationId: string;
  }

  const { calls, applicationId }: Props = $props();
  let back = $state.raw<BackStatus | null>(null);
  let sending = $state(false);
  let problem = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;
  let gone = false;

  onDestroy(() => {
    gone = true;
    clearTimeout(timer);
  });

  async function goBack(): Promise<void> {
    if (sending || back !== null) return;
    sending = true;
    problem = '';
    const answer = await calls.queue(applicationId);
    sending = false;
    if (gone) return;
    if (!answer.ok) {
      problem = answer.error.message;
      return;
    }
    back = answer.value;
    later();
  }

  function later(): void {
    clearTimeout(timer);
    if (back !== null && !backEnded(back)) {
      const id = back.id;
      timer = setTimeout(() => void read(id), 2500);
    }
  }

  async function read(id: string): Promise<void> {
    const answer = await calls.status(id);
    if (gone) return;
    if (!answer.ok || answer.value === null) {
      problem = answer.ok ? 'The hub no longer has this way back.' : answer.error.message;
      return;
    }
    back = answer.value;
    later();
  }
</script>

<section class="back" aria-label="Earlier images">
  {#if back === null}
    <p>Go back to the images of the version before this update. This does not bring back data: volumes keep what the newer version wrote.</p>
    <FormButton size="sm" busy={sending} onclick={() => void goBack()}>Go back to earlier images</FormButton>
  {:else}
    <p role="status">{backMessage(back)}</p>
  {/if}
  {#if problem !== ''}<p class="error" role="alert">{problem}</p>{/if}
</section>

<style>
  .back {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    margin-block-start: var(--space-3);
  }

  p {
    margin: 0;
  }

  .error {
    color: var(--status-down);
  }
</style>
