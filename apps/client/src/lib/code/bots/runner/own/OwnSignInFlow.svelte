<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import { type AgentThreadLaunchProgram, hubSignInApi } from '../../api';
  import ChallengeReply from './ChallengeReply.svelte';
  import CodeToEnter from './CodeToEnter.svelte';
  import { OwnSignIn } from './sign-in.svelte';
  import { VENDORS } from './vendors';
  import { beginVisit, type Visit, writeNow } from './visit';

  interface Props {
    program: AgentThreadLaunchProgram;
    name: string;
    /** The hub has a sign-in now: this one takes its place when it works. */
    replaces: boolean;
    /** The hub's way for one account of the program (IT-10). Without it, the one sign-in of the program. */
    api?: ReturnType<typeof hubSignInApi> | undefined;
    /** The click that led here already started the visit, so the sign-in starts with no second one. */
    begun?: Visit | undefined;
    opener?: (() => LinkOpening) | undefined;
    onSignedIn: () => Promise<void>;
  }

  const { program, name, replaces, api, begun, opener, onSignedIn }: Props = $props();
  // The owner makes this again for each program.
  const flow = untrack(() => new OwnSignIn(api ?? hubSignInApi(useHub()), program, () => void onSignedIn()));
  const vendor = $derived(VENDORS[program].name);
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

  /** The link opens the page by itself; the code goes along when it is not on the clipboard yet. */
  function carry(): void {
    const code = flow.challenge?.code ?? null;
    if (code !== null && flow.arrival?.copied === false) void writeNow(code).then((done) => { if (done) flow.copied(); });
  }

  untrack(() => { if (begun !== undefined) flow.start(begun); });
  onDestroy(() => { flow.cancel(); });
</script>

<!-- The sign-in of the hub itself at the page of the vendor (IT-3, IT-9, K12 Section 8.4). -->
<div class="flow">
  {#if flow.open}
    <div class="now">
      {#if flow.challenge !== null}
        {#key flow.challenge}
          {#if flow.challenge.code === null}<ChallengeReply {flow} {vendor} />{:else}<CodeToEnter code={flow.challenge.code} {vendor} copied={flow.arrival?.copied === true} oncopied={() => { flow.copied(); }} />{/if}
          <p>Check that the page is from {vendor} and names {name}.</p>
        {/key}
      {/if}
      <p role="status">{words}</p>
      <div class="acts">
        {#if flow.challenge !== null && flow.arrival !== null}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the page of the vendor, checked against its fixed address -->
          <a class:main={!flow.arrival.opened} href={flow.challenge.url} target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer" onclick={carry}>{flow.arrival.opened ? 'Open the page again' : `Open the ${vendor} page`}</a>
        {/if}
        <FormButton tone="ghost" size="sm" onclick={() => { flow.cancel(); }}>Cancel sign-in</FormButton>
      </div>
    </div>
  {:else}
    <p role="status">{words}</p>
    {#if flow.problem !== null}<p class="problem" role="alert">{flow.problem}</p>{/if}
    <div><FormButton size={replaces ? 'sm' : 'md'} tone={replaces ? 'secondary' : 'primary'} onclick={() => { flow.start(beginVisit(program, opener)); }}>{replaces ? 'Sign in again' : `Sign in with ${vendor}`}</FormButton></div>
  {/if}
</div>

<style>
  .flow,
  .now {
    display: grid;
    gap: var(--space-3);
  }

  .now {
    padding: var(--space-5);
    border-radius: var(--radius-panel);
    background: var(--accent-tint);
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  a {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--control-sm);
    padding-inline: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--surface-base);
    color: var(--text);
    font-size: var(--text-sm);
    text-decoration: none;
  }

  a:hover {
    background: var(--surface-hover);
  }

  a.main {
    min-block-size: var(--control-md);
    background: var(--accent);
    color: var(--on-accent);
    font-weight: var(--weight-medium);
  }

  a.main:hover {
    background: var(--accent-hover);
  }

  a:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  @media (pointer: coarse) {
    a { min-block-size: var(--target-min-touch); }
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  p:empty {
    display: none;
  }

  .problem {
    color: var(--status-down-text);
  }
</style>
