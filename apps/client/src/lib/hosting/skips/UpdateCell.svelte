<script lang="ts">
  import type { UpdateMark } from '$lib/containers/rows';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { HostingStore } from '../store.svelte';

  /** HOST-056: the answer for one container, with Ignore beside a newer image and Undo beside an ignored one. */
  const { store, machineId, name, mark, words }: {
    store: HostingStore; machineId: string; name: string; mark: UpdateMark | null; words: string;
  } = $props();

  let busy = $state(false);
  let problem = $state('');

  async function change(ignore: boolean, shown: UpdateMark): Promise<void> {
    busy = true;
    problem = ignore ? await store.ignoreUpdate(machineId, shown) : await store.restoreUpdate(machineId, shown);
    busy = false;
  }
</script>

{words}
{#if store.canIgnore && mark?.state === 'NEWER_IMAGE' && mark.digest !== null}
  <FormButton size="sm" tone="ghost" {busy} pendingLabel="Ignoring" aria-label="Ignore this update for {name}"
    title="Hidden until a newer image comes out" onclick={() => void change(true, mark)}>Ignore</FormButton>
{:else if store.canIgnore && mark?.state === 'SKIPPED'}
  <FormButton size="sm" tone="ghost" {busy} pendingLabel="Undoing" aria-label="Show the update for {name} again"
    onclick={() => void change(false, mark)}>Undo</FormButton>
{/if}
{#if problem !== ''}<span class="problem" role="alert">{problem}</span>{/if}

<style>
  .problem {
    display: block;
    color: var(--status-down-text);
  }
</style>
