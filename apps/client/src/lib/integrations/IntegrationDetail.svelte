<script lang="ts">
  import { resolve } from '$app/paths';
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import AgentSignIn from '$lib/code/bots/runner/AgentSignIn.svelte';
  import RunnerFact from '$lib/code/bots/runner/RunnerFact.svelte';
  import { STATE_WORDS } from '$lib/code/bots/words';
  import OwnCloud from '$lib/devices/own-cloud/OwnCloud.svelte';
  import ActionLink from '$lib/forms/ActionLink.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import ReadingDetail from '$lib/library/accounts/ReadingDetail.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import SourceAccounts from '$lib/sources/SourceAccounts.svelte';
  import ExitKeyPart from '$lib/vpn/exit-key/ExitKeyPart.svelte';
  import { usageDialog } from '$lib/agent-usage/modal/dialog.svelte';
  import { LOCAL_PROGRAMS } from '$lib/code/sign-in/local-agents.svelte';
  import AccountsPart from './agents/AccountsPart.svelte';
  import OnThisComputer from './local/OnThisComputer.svelte';
  import ConnectStep from './add/ConnectStep.svelte';
  import { programOf } from './add/ways';
  import { onArrival } from './detail/arrival.svelte';
  import { alsoFor, exitKeyFor } from './detail/exit-key';
  import NextAction from './detail/NextAction.svelte';
  import type { IntegrationsState } from './integrations.svelte';
  import { botsOnHub, type Integration, LOCAL_WORDS } from './list';
  import StandingMark from './StandingMark.svelte';

  interface Props {
    integrations: IntegrationsState;
    row: Integration;
    /** False while the page is out of sight. */
    active: boolean;
    /** The person connected it just now, so the way on shows. */
    fresh: boolean;
    /** The cloud account that the person connected just now: "New server" opens with it (CVM-035). */
    startWith?: string | undefined;
    onback: () => void;
    onadd: () => void;
    /** The hub took a first sign-in or account from the form of this detail. */
    onconnected: () => void;
    now?: (() => Date) | undefined;
    opener?: (() => LinkOpening) | undefined;
  }

  const { integrations, row, active, fresh, startWith, onback, onadd, onconnected, now, opener }: Props = $props();
  const id = $props.id();
  const hub = useHub();
  const exitKey = $derived(exitKeyFor(row.id, hub));
  const also = $derived(alsoFor(exitKey));
  const program = $derived(programOf(row));
  const local = $derived(row.kind === 'local' ? LOCAL_PROGRAMS.find((each) => each === row.key) : undefined);
  /** The clouds have this button beside their servers. */
  const addable = $derived(row.kind !== 'cloud' && (integrations.accountsOf(row) ?? 0) > 0);
  const provider = $derived(row.kind === 'cloud' ? integrations.providers.find((each) => each.key === row.key) : undefined);
  // The form of a first account leaves the page with the account that it made, so the detail tells of it.
  onArrival(() => integrations.accountsOf(row), () => { onconnected(); });
  const keyed = $derived((integrations.accounts?.of(row.key) ?? []).toSorted((a, b) => b.addedAt.localeCompare(a.addedAt))[0]?.kind === 'API_KEY');
  const users = $derived(program === undefined ? [] : botsOnHub(integrations.bots.list, program));
</script>

<section aria-labelledby="{id}-name">
  <header>
    <span class="back"><FormButton reflow tone="ghost" icon="carbon:arrow-left" onclick={onback}>Back</FormButton></span>
    <BrandMark mark={row.mark} />
    <div class="who">
      <h3 id="{id}-name" tabindex="-1">{row.name}</h3>
      {#if local !== undefined && integrations.local !== null}<p>{LOCAL_WORDS[integrations.local.standings[local]]}</p>{:else}<StandingMark standing={row.standing} />{/if}
    </div>
    {#if addable}<FormButton icon="carbon:add" onclick={onadd}>Add account</FormButton>{/if}
  </header>
  {#if fresh}<NextAction {row} {keyed} />{/if}
  {#if local !== undefined && integrations.local !== null}
    <div class="part"><OnThisComputer local={integrations.local} program={local} {opener} /></div>
  {:else if program !== undefined}
    {#if integrations.accounts !== undefined}
      <div class="part"><AccountsPart accounts={integrations.accounts} bots={integrations.bots} {program} {now} {opener} /></div>
    {:else}
      <div class="part"><AgentSignIn bots={integrations.bots} signIns={integrations.signIns} {program} {opener} onsigned={onconnected} /></div>
    {/if}
    <div class="part">
      <h4>Used by</h4>
      {#if users.length > 0}
        <ul>{#each users as bot (bot.id)}<li>{bot.name}<span>{STATE_WORDS[bot.state]}</span></li>{/each}</ul>
      {:else}
        <p>No bot on the hub uses it yet.</p>
      {/if}
      <div class="links">
        <ActionLink icon="carbon:terminal" href={resolve('/code')}>Open Code</ActionLink>
        <FormButton reflow icon="carbon:chart-line" onclick={() => { usageDialog.show(); }}>Agent usage</FormButton>
      </div>
    </div>
    <div class="part"><RunnerFact bots={integrations.bots} {program} /></div>
  {:else if provider !== undefined}
    <div class="part"><OwnCloud cloud={integrations.cloud} {provider} {active} {also} {startWith} /></div>
    {#if exitKey !== undefined}<div class="part"><ExitKeyPart {exitKey} /></div>{/if}
  {:else if integrations.accountsOf(row) === 0}
    <div class="part"><ConnectStep {integrations} {row} begun={{}} also={undefined} {opener} onconnected={() => undefined} /></div>
  {:else if row.kind === 'reading'}
    <div class="part"><ReadingDetail reading={integrations.reading} service={row.key} {active} adding={false} /></div>
  {:else}
    <div class="part"><SourceAccounts store={integrations.sources} source={row} adding={false} {now} {opener} /></div>
  {/if}
</section>

<style>
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-5);
  }

  .who {
    display: grid;
    flex: 1 1 calc(var(--space-16) * 2);
    gap: var(--space-1);
    min-inline-size: 0;
  }

  h3 {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  h3:focus {
    outline: none;
  }

  .part {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    overflow-wrap: anywhere;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-5);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .part:empty {
    display: none;
  }

  h4 {
    margin: 0;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  ul {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    font-size: var(--text-sm);
    list-style: none;
  }

  li {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
  }

  li span {
    color: var(--text-secondary);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .links {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .back {
    display: none;
  }

  /* Narrow, the detail takes the place of the list (ITG-010). */
  @container integrations (max-inline-size: 44rem) {
    .back { display: contents; }

    header,
    .part { padding-inline: var(--space-4); }
  }
</style>
