<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import type { SignInProgram } from '$lib/agent-threads/live/wire/sign-in';
  import type { LocalAgents } from '$lib/code/sign-in/local-agents.svelte';
  import { LocalSignIn } from '$lib/code/sign-in/local-sign-in.svelte';
  import SignInChoice from '$lib/code/sign-in/SignInChoice.svelte';
  import SignInProgress from '$lib/code/sign-in/SignInProgress.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';

  /** The owner makes this again for each tool. */
  const { agents, program }: { agents: LocalAgents; program: SignInProgram } = $props();
  const flow = untrack(() => new LocalSignIn((action) => agents.call(action), () => void agents.load()));
  let choosing = $state(false);

  untrack(() => void flow.resume(program));
  onDestroy(() => { flow.leave(); });
</script>

<SignInProgress {flow} />
{#if !flow.open}
  {#if program === 'copilot' || choosing}
    <SignInChoice {flow} {program} />
  {:else}
    <div><FormButton size="sm" onclick={() => { choosing = true; }}>Sign in</FormButton></div>
  {/if}
{/if}
