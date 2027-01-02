<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import type { SignInProgram } from '$lib/agent-threads/live/wire/sign-in';
  import { programName } from '$lib/agent-threads/thread';
  import type { LocalAgents } from '$lib/code/sign-in/local-agents.svelte';
  import { LocalSignIn } from '$lib/code/sign-in/local-sign-in.svelte';
  import SignInChoice from '$lib/code/sign-in/SignInChoice.svelte';
  import SignInProgress from '$lib/code/sign-in/SignInProgress.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ProviderTools from '$lib/metrics/daemon/tools/ProviderTools.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';

  interface Props {
    local: LocalAgents;
    /** The owner makes this again for each program. */
    program: SignInProgram;
    opener?: (() => LinkOpening) | undefined;
  }

  const { local, program, opener }: Props = $props();
  const flow = untrack(() => new LocalSignIn((action) => local.call(action), () => { adding = false; void local.load(); }));
  const name = $derived(programName(program));
  const standing = $derived(local.standings[program]);
  /** OpenCode works with several providers, so a second sign-in comes beside the first. */
  let adding = $state(false);
  let tools = $state(false);
  const choosing = $derived(!flow.open && (standing === 'signed_out' || standing === 'unknown' || adding));

  untrack(() => void flow.resume(program));
  onDestroy(() => { flow.leave(); });
</script>

<h4>On this computer</h4>
{#if standing === 'asking' && !flow.open}
  <p role="status">Asking {name}…</p>
{:else if standing === 'missing'}
  <div class="line">
    <div><strong>Not installed</strong><p>Install it in Code tools, then sign in here.</p></div>
    <FormButton size="sm" aria-expanded={tools} onclick={() => { tools = !tools; }}>{tools ? 'Hide Code tools' : 'Open Code tools'}</FormButton>
  </div>
  {#if tools}<ProviderTools owns={() => Promise.resolve(true)} only={program} onchanged={() => void local.load()} />{/if}
{:else}
  {#if standing === 'signed_in' && !flow.open}
    <div class="line">
      <div><strong>Signed in</strong><p>{name} can start threads on this computer.</p></div>
      {#if program === 'copilot'}
        <SignInChoice {flow} {program} {opener} again />
      {:else if !adding}
        <FormButton size="sm" onclick={() => { adding = true; }}>Add another sign-in</FormButton>
      {/if}
    </div>
  {:else if standing === 'unknown' && !flow.open}
    <p role="status">{name} did not say if somebody is signed in.</p>
  {/if}
  <SignInProgress {flow} panel {opener} />
  {#if choosing}
    <SignInChoice {flow} {program} {opener} again={standing === 'signed_in'} />
    {#if adding}<div><FormButton size="sm" tone="ghost" onclick={() => { adding = false; }}>Cancel</FormButton></div>{/if}
  {/if}
  {#if program === 'opencode' && standing === 'signed_in'}
    <p>The free models of OpenCode stay off: their provider can use your work to improve its service.</p>
  {/if}
  <p>{name} signs in on the computer that runs it. The sign-in stays in {name}. Anima does not read it, and the hub gets no copy.</p>
{/if}

<style>
  h4 {
    margin: 0;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  strong {
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  .line > div:first-child {
    flex: 1 1 calc(var(--space-16) * 3);
    min-inline-size: 0;
  }
</style>
