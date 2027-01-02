<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { AgentThreadLaunchProgram } from '../bots/api';
  import { VENDORS } from '../bots/runner/own/vendors';
  import { accountFor, type AgentAccount, faultWords, fixWords, hasChoice, needsSignIn, type Wanted } from './choice';
  import type { AccountMenu } from './menu.svelte';

  interface Props {
    menu: AccountMenu;
    program: AgentThreadLaunchProgram;
    held: readonly AgentAccount[];
    wanted: Wanted;
    nodes: ReadonlyMap<string, string>;
    /** The hub would pick the machine, but it holds the account that the person named. */
    anyDevice?: boolean;
    /** The computer that the person chose: its own sign-in applies there. */
    computer?: string | undefined;
  }

  const { menu, program, held, wanted, nodes, anyDevice = false, computer }: Props = $props();
  const chosen = $derived(accountFor(held, wanted));
</script>

<!-- What the chosen account means for this start, when it is not plain: a refusal with its repair, or the place that it forces. -->
{#if !hasChoice(held, wanted)}
  <!-- With one account nothing was asked, so there is nothing to say. -->
{:else if computer !== undefined}
  <p>{computer} uses its own {programName(program)} sign-in.</p>
{:else if chosen !== undefined && needsSignIn(chosen)}
  <p class="warn" role="status">
    <span>{faultWords(chosen, { nodes, vendor: VENDORS[program].name, now: new Date() })}</span>
    {#if menu.fixing === null}<FormButton size="sm" onclick={() => { menu.fix(chosen, program); }}>{fixWords(chosen)}</FormButton>{/if}
  </p>
{:else if chosen !== undefined && anyDevice && wanted !== null}
  <p role="status">With {chosen.label} it runs on the hub, because the hub holds that account.</p>
{/if}

<style>
  p {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    align-items: center;
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .warn {
    color: var(--status-warning-text);
  }

  @media (pointer: coarse) {
    .warn :global(button) { min-block-size: var(--target-min-touch); }
  }
</style>
