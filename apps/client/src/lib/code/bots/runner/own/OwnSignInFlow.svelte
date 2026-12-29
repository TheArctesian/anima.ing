<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import ChallengeReply from './ChallengeReply.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import { type AgentThreadLaunchProgram, hubSignInApi } from '../../api';
  import { OwnSignIn } from './sign-in.svelte';

  interface Props {
    program: AgentThreadLaunchProgram;
    name: string;
    /** The hub has a sign-in now: this one takes its place when it works. */
    replaces: boolean;
    onSignedIn: () => Promise<void>;
  }

  const { program, name, replaces, onSignedIn }: Props = $props();
  // The owner makes this again for each program.
  const flow = untrack(() => new OwnSignIn(hubSignInApi(useHub()), program, () => void onSignedIn()));
  const vendor = $derived(program === 'codex' ? 'OpenAI' : 'Anthropic');
  const words = $derived({
    idle: '',
    starting: 'Starting the sign-in…',
    installing: `The hub installs ${name} first. This can take a few minutes.`,
    challenge: '',
    checking: `Checking with ${vendor}…`,
    succeeded: `The hub is signed in to ${name}.`,
    failed: `The sign-in did not complete.${replaces ? ' The hub keeps the sign-in that it had.' : ''}`,
    expired: 'The sign-in ended after 10 minutes. Start it again.',
    cancelled: 'Sign-in cancelled.',
  }[flow.phase]);

  onDestroy(() => { flow.cancel(); });
</script>

<!-- The sign-in of the hub itself at the page of the vendor (IT-3, K12 Section 8.4). -->
<div class="flow">
  {#if flow.challenge !== null}
    <ol>
      <li>
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the page of the vendor, checked against its fixed address -->
        <a href={flow.challenge.url} target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer">Open the {vendor} page</a>
        <span>Check that the page is from {vendor} and names {name}.</span>
      </li>
      {#if flow.challenge.code !== null}
        <li>
          <CopyText text={flow.challenge.code} label="Enter this code there" />
        </li>
      {:else}
        <li>
          {#key flow.challenge}
            <ChallengeReply {flow} />
          {/key}
        </li>
      {/if}
    </ol>
  {/if}
  <p role="status">{words}</p>
  {#if flow.problem !== null}<p class="problem" role="alert">{flow.problem}</p>{/if}
  <div>
    {#if flow.open}
      <FormButton size="sm" onclick={() => { flow.cancel(); }}>Cancel sign-in</FormButton>
    {:else}
      <FormButton size="sm" tone={replaces ? 'secondary' : 'primary'} onclick={() => { flow.start(); }}>{replaces ? 'Sign in again' : 'Sign in'}</FormButton>
    {/if}
  </div>
</div>

<style>
  .flow,
  ol {
    display: grid;
    gap: var(--space-3);
  }

  ol {
    margin: 0;
    padding-inline-start: var(--space-5);
  }

  li > span {
    display: block;
    color: var(--text-secondary);
  }

  a {
    color: var(--accent);
    text-underline-offset: var(--space-1);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
  }

  p:empty {
    display: none;
  }

  .problem {
    color: var(--status-down-text);
  }
</style>
