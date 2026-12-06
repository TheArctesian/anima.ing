<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { PullRequestContext, PullRequestLink } from '$lib/agent-threads/workspace/recorded-pull-request';
  import type { LinkedPullRequest } from '$lib/projects/work/linked-pull-request';
  import { desktopWebView } from '$lib/desktop/web-view/web-view';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Control from '../../details/row/Control.svelte';
  import GitIcon from '../GitIcon.svelte';
  import { usePullRequestChecks } from './context';
  import { checkCounts } from './labels';

  const { thread }: { thread: string } = $props();
  const checks = usePullRequestChecks();
  let context = $state<PullRequestContext | null>();
  let live = $state<LinkedPullRequest | null>(null);
  let candidate = $state<PullRequestLink>();
  let number = $state<number>();
  let busy = $state(false);
  let editing = $state(false);
  let problem = $state<string>();
  let active = true;
  let generation = 0;
  const valid = $derived(number !== undefined && Number.isInteger(number) && number > 0 && number <= 2_147_483_647);
  onDestroy(() => { active = false; });

  $effect(() => {
    if (checks === undefined) return;
    void checks.versions.get(thread);
    if (document.visibilityState === 'visible') void load(false);
  });

  async function load(fresh: boolean): Promise<void> {
    if (checks === undefined) return;
    const own = ++generation;
    const result = await checks.state(thread, { pr: 'read', only_if_linked: true });
    if (!active || own !== generation || editing || document.visibilityState !== 'visible') return;
    const scope = result.ok ? result.value : null;
    const read = scope === null ? null : await checks.checks(scope, fresh);
    if (!active || own !== generation || editing || document.visibilityState !== 'visible') return;
    context = scope;
    live = read;
    if (fresh) checks.changed(thread);
    if (fresh && live === null) problem = 'Checks are unavailable for the current worktree commit.';
  }

  async function open(): Promise<void> {
    if (checks === undefined || busy) return;
    generation += 1;
    busy = true;
    editing = true;
    candidate = undefined;
    problem = undefined;
    number = undefined;
    context = undefined;
    const result = await checks.state(thread, { pr: 'read' });
    if (!active) return;
    busy = false;
    if (result.ok) context = result.value;
    else problem = result.words;
  }

  async function lookUp(): Promise<void> {
    if (checks === undefined || context == null || number === undefined || !valid || busy) return;
    busy = true;
    problem = undefined;
    candidate = undefined;
    const result = await checks.candidate(context.head, number);
    if (!active) return;
    busy = false;
    if (result.ok && result.value.number === number) candidate = result.value;
    else if (!result.ok) problem = result.words;
  }

  async function attach(): Promise<void> {
    if (checks === undefined || candidate === undefined || candidate.number !== number || busy) return;
    busy = true;
    const result = await checks.state(thread, { pr: 'attach', link: candidate });
    if (!active) return;
    busy = false;
    if (result.ok) {
      close();
      await load(false);
    } else problem = result.words;
  }

  async function detach(): Promise<void> {
    if (checks === undefined || context?.linked == null || busy) return;
    busy = true;
    problem = undefined;
    const result = await checks.state(thread, { pr: 'detach', expected: context.head, number: context.linked.number });
    if (!active) return;
    busy = false;
    if (result.ok) {
      context = result.value;
      live = null;
    } else problem = result.words;
  }

  async function refresh(): Promise<void> {
    if (checks === undefined || busy) return;
    busy = true;
    problem = undefined;
    await load(true);
    if (!active) return;
    busy = false;
    checks.changed(thread);
  }

  function close(): void {
    if (busy) return;
    editing = false;
    candidate = undefined;
    problem = undefined;
  }
</script>

<svelte:document onvisibilitychange={() => {
  if (document.visibilityState === 'visible' && !editing) void load(false);
}} />
{#if checks !== undefined}
  {#if context?.linked != null && !editing}
    <Control blocked={live === null} onclick={() => {
      if (live !== null) void desktopWebView.openSystemBrowser(live.url).catch(() => { problem = 'The browser could not open this pull request.'; });
    }}>
      <GitIcon name="git-pull-request" />
      <span class="details-label">Pull request #{context.linked.number}</span>
    </Control>
    <p role="status">{live === null ? 'Checks unavailable for the current commit.' : checkCounts(live)}</p>
    <div class="actions">
      <FormButton size="sm" {busy} onclick={() => { void refresh(); }}>Refresh checks</FormButton>
      <FormButton size="sm" disabled={busy} onclick={() => { void detach(); }}>Unlink</FormButton>
    </div>
  {:else}
    <Control blocked={busy} onclick={() => { void open(); }}>
      <GitIcon name="git-pull-request" />
      <span class="details-label">Link existing pull request</span>
    </Control>
  {/if}
  {#if problem !== undefined && !editing}<p role="alert">{problem}</p>{/if}
{/if}

<Modal open={editing} title="Link existing pull request" onClose={close} preset="md">
  {#if context != null}
    <p><code>{context.head.repository}</code> · <code>{context.head.branch}</code> · <code>{context.head.commit}</code></p>
    <label>Pull request number <input type="number" min="1" max="2147483647" bind:value={number} disabled={busy} oninput={() => { candidate = undefined; }} /></label>
    {#if candidate !== undefined}<p>Pull request #{candidate.number} matches this branch and commit.</p>{/if}
  {/if}
  {#if problem !== undefined}<p role="alert">{problem}</p>{/if}
  {#snippet footer()}
    <FormButton disabled={busy} onclick={close}>Cancel</FormButton>
    {#if candidate === undefined}
      <FormButton tone="primary" {busy} disabled={!valid || context == null} onclick={() => { void lookUp(); }}>Find pull request</FormButton>
    {:else}
      <FormButton tone="primary" {busy} onclick={() => { void attach(); }}>Link pull request</FormButton>
    {/if}
  {/snippet}
</Modal>

<style>
  p { margin: var(--space-1) var(--details-row-pad); color: var(--code-quiet-text); font-size: var(--code-text-meta); overflow-wrap: anywhere; }
  label { display: grid; gap: var(--space-1); }
  .actions { display: flex; flex-wrap: wrap; gap: var(--space-1); padding-inline: var(--details-row-pad); }
</style>
