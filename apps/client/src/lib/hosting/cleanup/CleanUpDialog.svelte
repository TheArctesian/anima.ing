<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { ContainerStorage } from '$lib/containers/api';
  import type { DockerPruneMember } from '$lib/hub/generated/graphql';
  import type { CleanUpCalls, PruneStatus } from './api';
  import { CHOICES, ended, freeable, pruneMessage, removedLines } from './cleanup';

  interface Props {
    calls: CleanUpCalls;
    machine: { id: string; name: string };
    onClose: () => void;
    /** The wait between two reads of a queued clean-up. */
    every?: number;
  }

  const { calls, machine, onClose, every = 2000 }: Props = $props();
  const ids = $props.id();
  let chosen = $state<DockerPruneMember[]>(CHOICES.map((choice) => choice.member));
  let storage = $state.raw<ContainerStorage | null>(null);
  let prune = $state.raw<PruneStatus | null>(null);
  let busy = $state(false);
  let problem = $state('');

  $effect(() => {
    void calls.storage(machine.id).then((answer) => {
      if (answer.ok) storage = answer.value;
    });
  });

  $effect(() => {
    const current = prune;
    if (current === null || ended(current)) return;
    const timer = setTimeout(() => {
      void calls.status(current.id).then((answer) => {
        if (answer.ok && answer.value !== null) prune = answer.value;
        else if (!answer.ok) problem = answer.error.message;
      });
    }, every);
    return () => {
      clearTimeout(timer);
    };
  });

  async function queue(): Promise<void> {
    if (busy || chosen.length === 0) return;
    busy = true;
    problem = '';
    const answer = await calls.queue({ deviceId: machine.id, what: chosen });
    busy = false;
    if (answer.ok) prune = answer.value;
    else problem = answer.error.message;
  }
</script>

<Modal open title="Clean up {machine.name}" describedBy="{ids}-about" preset="sm" {onClose}>
  <p id="{ids}-about">Anima removes what no application on this machine uses. Volumes are kept: a volume goes only when its application is removed.</p>
  {#if prune === null}
    <fieldset>
      <legend>Remove</legend>
      {#each CHOICES as choice (choice.member)}
        {@const free = freeable(storage, choice)}
        <label class="choice">
          <input type="checkbox" value={choice.member} bind:group={chosen} />
          <span><strong>{choice.label}</strong>{#if free !== null}<span class="free"> · up to {free}</span>{/if}<br /><span class="line">{choice.line}</span></span>
        </label>
      {/each}
    </fieldset>
  {:else}
    <p role="status">{pruneMessage(prune)}</p>
    {#if removedLines(prune).length > 0}
      <ul>{#each removedLines(prune) as line (line)}<li>{line}</li>{/each}</ul>
    {/if}
  {/if}
  {#if problem !== ''}<p class="error" role="alert">{problem}</p>{/if}
  {#snippet footer()}
    {#if prune === null}
      <FormButton data-autofocus onclick={onClose}>Cancel</FormButton>
      <FormButton tone="danger" {busy} aria-disabled={chosen.length === 0} onclick={() => void queue()}>Clean up</FormButton>
    {:else}
      <FormButton data-autofocus onclick={onClose}>Close</FormButton>
    {/if}
  {/snippet}
</Modal>

<style>
  fieldset {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    border: 0;
  }

  .choice {
    display: flex;
    align-items: start;
    gap: var(--space-2);
  }

  .free,
  .line {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .error {
    color: var(--status-down);
  }
</style>
