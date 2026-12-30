<script lang="ts">
  import { ago } from '$lib/agent-threads/thread';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { SessionReference } from './api';
  import type { SessionsState } from './sessions.svelte';
  import { byNode, programWords, sessionTitle } from './words';

  interface Props {
    sessions: SessionsState;
  }

  const { sessions }: Props = $props();
  let found = $state.raw<readonly SessionReference[]>([]);
  let nodes = $state.raw<ReadonlyMap<string, string>>(new Map());
  let after = $state<string | null>(null);
  let problem = $state<string | null>(null);
  let busy = $state(false);
  let read = $state.raw(new Date(0));
  const groups = $derived(byNode(found, nodes));

  async function page(from: string | null): Promise<void> {
    busy = true;
    const result = await sessions.api.references(false, from);
    busy = false;
    if (!result.ok) {
      problem = result.error.message;
      return;
    }
    problem = null;
    found = from === null ? result.value.references : [...found, ...result.value.references];
    nodes = result.value.nodes;
    after = result.value.after;
    read = new Date();
  }

  // Each opening reads the sessions of the nodes again: the sessions that are not in Code yet (OD-THR148 A).
  $effect(() => {
    if (sessions.dialog === 'import') void page(null);
  });

  async function take(reference: SessionReference): Promise<void> {
    problem = await sessions.import(reference.id);
    if (problem === null) found = found.filter((each) => each.id !== reference.id);
  }
</script>

<!-- The sessions of each computer that Code can import (THR-286): Claude Code and Codex, also those that Anima did not start. -->
<Modal solid open={sessions.dialog === 'import'} title="Import a session" onClose={() => (sessions.dialog = null)} preset="lg" size="form">
  <p class="about">An imported session shows in Code with its computer. The hub keeps a reference only: the content stays on the computer, and Code reads it from there when the computer is up.</p>
  {#if problem !== null}<p class="problem" role="alert">{problem}</p>{/if}
  {#if groups.length === 0 && !busy}
    <p class="about">No session to import. A computer lists its sessions when its daemon runs.</p>
  {/if}
  {#each groups as group (group.node)}
    <section aria-label={group.name}>
      <h3>{group.name}</h3>
      <ul>
        {#each group.references as reference (reference.id)}
          <li>
            <span class="what">
              <span class="title">{sessionTitle(reference)}</span>
              <span class="meta">{programWords(reference.program)}{reference.repository === null ? '' : ` · ${reference.repository}`} · {ago(new Date(reference.activityAt), read)}</span>
            </span>
            <FormButton size="sm" tone="secondary" onclick={() => take(reference)} aria-label="Import {sessionTitle(reference)}">Import</FormButton>
          </li>
        {/each}
      </ul>
    </section>
  {/each}
  {#if after !== null}<FormButton size="sm" tone="ghost" disabled={busy} onclick={() => page(after)}>Show more sessions</FormButton>{/if}
  {#snippet footer()}<FormButton tone="secondary" onclick={() => (sessions.dialog = null)}>Done</FormButton>{/snippet}
</Modal>

<style>
  .about,
  .meta {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .problem {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }

  h3 {
    margin: var(--space-4) 0 var(--space-1);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    gap: var(--space-3);
    align-items: center;
    padding-block: var(--space-2);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  .what {
    display: grid;
    flex: 1;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
