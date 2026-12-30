<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { programName } from '$lib/agent-threads/thread';
  import { botsApi, type HubSignIn, type AgentThreadLaunchProgram } from '../../bots/api';
  import { sourceChoices, type SourceChoice } from '../../bots/runner/sources';
  import { refusalWords } from '../../bots/bots.svelte';

  let { program, nodes, copy, refresh, disabled, busy = $bindable(false) }: {
    program: AgentThreadLaunchProgram;
    nodes: ReadonlyMap<string, string>;
    copy: HubSignIn | undefined;
    refresh: () => Promise<void>;
    disabled: boolean;
    busy: boolean;
  } = $props();
  const api = botsApi(useHub());
  const name = $derived(programName(program));
  let expanded = $state(false);
  let loading = $state(false);
  let problem = $state('');
  let choices = $state.raw<SourceChoice[]>([]);
  let pending = $state.raw<SourceChoice | 'remove' | null>(null);
  const blocked = $derived(disabled || busy);
  function origin(device: string | null): string {
    return device === null ? 'the hub itself' : nodes.get(device) ?? device;
  }
  const own = $derived(copy?.deviceId === null);
  const source = $derived(copy && origin(copy.deviceId));

  async function readSources(): Promise<void> {
    if (loading || busy) return;
    loading = true;
    problem = '';
    const answer = await api.sources(program);
    if (answer.ok) choices = sourceChoices(answer.value, program, name, nodes);
    else problem = refusalWords(answer);
    loading = false;
  }

  async function confirm(): Promise<void> {
    if (!pending || blocked) return;
    busy = true;
    const change = pending;
    const result = change === 'remove' ? await api.removeSignIn(program) : await api.copySignIn(program, change.device);
    pending = null;
    busy = false;
    if (!result.ok) {
      problem = result.error.code === 'CONFLICT' ? 'The sign-in changed. Refresh before trying again.' : refusalWords(result);
      return;
    }
    expanded = false;
    await refresh();
  }
</script>

<section aria-label={name + ' sign-in'}>
  <button type="button" class="account" aria-expanded={expanded} disabled={blocked} onclick={() => {
    expanded = !expanded;
    pending = null;
    if (expanded) void readSources();
  }}>
    <span>{copy ? 'Sign-in from ' + source : 'No sign-in on the hub'}</span>
    <strong>{expanded ? 'Close' : copy ? 'Manage' : 'Set up'}</strong>
  </button>
  {#if expanded}
    <div class="body">
      {#if pending !== null}
        {#if pending === 'remove'}
          <p>Remove the hub’s {name} sign-in? New sessions and bots using {name} on the hub will stop working. {own ? 'The hub deletes its own sign-in.' : `The original stays on ${source ?? 'the computer'}.`}</p>
        {:else}
          <p>{copy ? 'Replace the hub’s copy with' : 'Copy'} the {name} sign-in from {nodes.get(pending.device) ?? pending.device}? The hub keeps an encrypted copy for all its {name} sessions and bots.</p>
        {/if}
        <div class="actions">
          <button type="button" disabled={blocked} onclick={() => { pending = null; }}>Cancel</button>
          <button type="button" class:danger={pending === 'remove'} disabled={blocked} aria-busy={busy} onclick={confirm}>
            {busy ? 'Working…' : pending === 'remove' ? 'Remove sign-in' : 'Confirm copy'}
          </button>
        </div>
      {:else}
        {#if copy}
          <p>{own ? 'Signed in' : 'Copied'} {new Date(copy.copiedAt).toLocaleString()}</p>
          <button type="button" class="danger" disabled={blocked} onclick={() => { pending = 'remove'; }}>Remove from hub</button>
        {/if}
        {#if loading}
          <p role="status">Checking computers…</p>
        {:else if problem}
          <p role="alert">{problem}</p>
          <button type="button" onclick={refresh} disabled={blocked}>Refresh sign-ins</button>
        {:else if choices.length === 0}
          {#if copy}
            <p>No connected computer offers a replacement sign-in.</p>
          {:else}
            <p>Sign in to {name} on a connected computer first.</p>
          {/if}
        {:else}
          <strong>{copy ? 'Replace from a computer' : 'Copy from a computer'}</strong>
          {#each choices as choice (choice.device)}
            <div class="source">
              <button type="button" disabled={blocked || !choice.enabled} onclick={() => { pending = choice; }}>
                <span>{nodes.get(choice.device) ?? choice.device}</span><strong>{choice.enabled ? 'Copy' : 'Unavailable'}</strong>
              </button>
              {#if choice.reason}<p>{choice.reason}</p>{/if}
            </div>
          {/each}
          <p>After copying, turn sharing off on the source computer with <code>anima-daemon sign-ins deny {program}</code>.</p>
        {/if}
      {/if}
    </div>
  {/if}
</section>

<style>
  section { border-block: var(--border-thin) solid var(--border-subtle); font-size: var(--text-sm); }
  button { display: flex; gap: var(--space-2); align-items: center; min-block-size: var(--target-min-touch); padding: 0; background: transparent; color: var(--text); font: inherit; cursor: pointer; border: 0; text-align: start; }
  .account, .source button { inline-size: 100%; justify-content: space-between; }
  span { min-inline-size: 0; overflow-wrap: anywhere; }
  strong { font-weight: var(--weight-medium); flex-shrink: 0; }
  .body { display: grid; gap: var(--space-2); padding-block: var(--space-2) var(--space-3); }
  .actions { display: flex; justify-content: space-between; }
  .actions button { min-inline-size: var(--target-min-touch); justify-content: center; }
  .source { border-block-start: var(--border-thin) solid var(--border-subtle); }
  p { color: var(--text-secondary); line-height: var(--leading-normal); }
  code { overflow-wrap: anywhere; }
  .danger, [role="alert"] { color: var(--status-down-text); }
  button:disabled { color: var(--text-secondary); cursor: default; }
</style>
