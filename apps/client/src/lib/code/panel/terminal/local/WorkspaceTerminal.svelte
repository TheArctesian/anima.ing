<script lang="ts">
  import { onMount, tick } from 'svelte';
  import type { TerminalReply } from '$lib/agent-threads/workspace/terminal';
  import type { AddDraftContext } from '../../../composer/context/context';
  import type { TerminalCalls } from './calls';
  import LocalTerminalDrawer from './LocalTerminalDrawer.svelte';

  interface Props {
    thread: string;
    worktree: string | undefined;
    calls: TerminalCalls;
    onContext: AddDraftContext;
    sideDraft: boolean;
    onPreview: ((thread: string, port: string) => void) | undefined;
    remembered: { chosen?: string | undefined; unresolved?: string | undefined };
  }

  const { thread, worktree, calls, onContext, sideDraft, onPreview, remembered }: Props = $props();
  const fieldId = $props.id();
  let drawer = $state<LocalTerminalDrawer>();
  let sessions = $state<readonly string[]>();
  let chosen = $state<string>();
  let creating = $state(false);
  let unresolved = $state<string>();
  let problem = $state<string>();
  let current = false;

  onMount(() => {
    current = true;
    void restore();
    return () => { current = false; };
  });

  async function restore(): Promise<void> {
    const actual = await refresh();
    if (!current || actual === undefined) return;
    const maybeOpened = remembered.unresolved;
    if (maybeOpened !== undefined && actual.includes(maybeOpened)) {
      remembered.unresolved = undefined;
      remembered.chosen = maybeOpened;
      chosen = maybeOpened;
    } else {
      unresolved = maybeOpened;
      const previous = remembered.chosen;
      if (previous !== undefined && actual.includes(previous)) chosen = previous;
    }
  }

  async function refresh(): Promise<readonly string[] | undefined> {
    const result = await calls.call({ kind: 'list_sessions', thread });
    if (!current || result.kind !== 'sessions') return undefined;
    sessions = result.sessions;
    return result.sessions;
  }

  async function choose(session: string | undefined): Promise<void> {
    remembered.chosen = session;
    chosen = session;
    if (session === undefined) return;
    await tick();
    if (current && chosen === session) drawer?.open();
  }

  async function openNamed(): Promise<void> {
    if (creating || sessions === undefined) return;
    creating = true;
    problem = undefined;
    const session = unresolved ?? crypto.randomUUID();
    remembered.unresolved = session;
    const reply = await calls.call({ kind: 'session', thread, session, command: { kind: 'open', rows: 24, cols: 80 } });
    if (!current) return;
    await completeOpen(session, reply);
    if (current) creating = false;
  }

  async function completeOpen(session: string, reply: TerminalReply): Promise<void> {
    if (reply.kind === 'ready') {
      sessions = [...new Set([...(sessions ?? []), session])];
    } else if (reply.kind === 'refused' && reply.delivery === 'unknown') {
      unresolved = session;
      const actual = await refresh();
      if (!current) return;
      if (actual?.includes(session) !== true) {
        problem = 'The runner did not confirm whether the terminal opened.';
        return;
      }
    } else {
      unresolved = undefined;
      remembered.unresolved = undefined;
      problem = reply.kind === 'refused' ? reply.words : 'The runner did not confirm the new terminal.';
      return;
    }
    unresolved = undefined;
    remembered.unresolved = undefined;
    await choose(session);
  }

  function closed(session: string): void {
    sessions = sessions?.filter((each) => each !== session);
    if (chosen === session) void choose(undefined);
  }
</script>

<div class="workspace-terminal">
  {#if sessions !== undefined}
    <div class="sessions">
      <label for={fieldId}>Terminal session</label>
      <select id={fieldId} value={chosen ?? ''} disabled={creating} data-own-keys onchange={(event) => void choose(event.currentTarget.value || undefined)}>
        <option value="">Default terminal</option>
        {#each sessions as session (session)}<option value={session}>Terminal {session.slice(-8)}</option>{/each}
      </select>
      <button type="button" disabled={creating || sessions.length >= 4} onclick={() => void openNamed()}>{unresolved === undefined ? 'New terminal' : 'Retry new terminal'}</button>
      {#if creating}<span role="status">Opening terminal…</span>{/if}
      {#if problem !== undefined}<span role="alert">{problem}</span>{/if}
    </div>
  {/if}
  {#key chosen}
    <LocalTerminalDrawer bind:this={drawer} {thread} {worktree} {calls} {onContext} {sideDraft} {onPreview} session={chosen} onSessionClosed={closed} />
  {/key}
</div>

<style>
  .workspace-terminal {
    display: flex;
    flex-direction: column;
    block-size: 100%;
    min-block-size: 0;
    background: var(--surface-base);
    color: var(--text);
    font-size: var(--code-text-meta);
  }

  .sessions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-3);
    border-block-end: var(--border-thin) solid var(--code-line);
  }

  select, button {
    min-block-size: var(--control-sm);
    max-inline-size: 100%;
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: inherit;
    font: inherit;
  }

  select:focus-visible, button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  button:disabled { opacity: var(--opacity-disabled); }
  span[role='alert'] { color: var(--status-down-text); }
</style>
