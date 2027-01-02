<script lang="ts">
  import { type Snippet, untrack } from 'svelte';
  import { resolve } from '$app/paths';
  import { programName } from '$lib/agent-threads/thread';
  import { usePage } from '$lib/page/workspace/context';
  import type { AgentThreadLaunchProgram } from '../api';
  import type { BotsState } from '../bots.svelte';
  import RunnerFact from './RunnerFact.svelte';
  import { placeOf } from './runner';
  import { HubSignIns } from './sign-ins.svelte';

  interface Props {
    bots: BotsState;
    program: AgentThreadLaunchProgram;
    /** The account of the bot, when the hub holds accounts of the program. It takes the place of the one sign-in. */
    account?: Snippet | undefined;
  }

  const { bots, program, account }: Props = $props();
  const page = usePage();
  // The bots of the page are fixed for its life.
  const signIns = untrack(() => new HubSignIns(bots));
  const signIn = $derived(signIns.list?.find((each) => each.program === program));
  const name = $derived(programName(program));

  // The page stays mounted while the person copies the sign-in in Settings, so each return reads again.
  $effect(() => {
    if (page.active) void signIns.load();
  });
</script>

<!-- The place "the hub" of a bot: its runner, and if the hub has the sign-in of its program (THR-264, ITG-012). -->
<section class="place" aria-label="The hub as the place of this bot">
  <div class="fact"><RunnerFact {bots} {program} /></div>
  {#if account !== undefined}
    <div class="fact">
      {@render account()}
      <a href={resolve(`/settings?integration=agent-${program}#settings-integrations`)}>Manage in Settings</a>
    </div>
  {:else if signIns.list !== null}
    <div class="fact" class:off={signIn === undefined}>
      {#if signIn === undefined}
        <strong>The hub is not signed in to {name}</strong>
        <span>A bot on the hub runs only with a sign-in of its own, or a copy from one of your nodes.</span>
      {:else}
        <strong>The hub is signed in to {name}</strong>
        <span class="quiet">{placeOf(signIn, bots.nodes)} · {new Date(signIn.copiedAt).toLocaleString()}</span>
      {/if}
      <a href={resolve(`/settings?integration=agent-${program}#settings-integrations`)}>{signIn === undefined ? `Connect ${name} in Settings` : 'Manage in Settings'}</a>
    </div>
  {/if}
  {#if signIns.problem !== null}<p class="problem" role="status">{signIns.problem}</p>{/if}
</section>

<style>
  .place {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .fact {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    font-size: var(--text-sm);
  }

  .fact:empty {
    display: none;
  }

  .fact.off strong {
    color: var(--status-warning-text);
  }

  strong {
    font-weight: var(--weight-medium);
  }

  .quiet {
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  a {
    align-self: flex-start;
    color: var(--accent);
    text-underline-offset: var(--space-1);
  }

  @media (pointer: coarse) {
    a {
      display: inline-flex;
      align-items: center;
      min-block-size: var(--target-min-touch);
    }
  }

  .problem {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--code-text-meta);
  }
</style>
