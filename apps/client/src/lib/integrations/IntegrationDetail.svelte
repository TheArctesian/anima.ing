<script lang="ts">
  import { resolve } from '$app/paths';
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import AgentSignIn from '$lib/code/bots/runner/AgentSignIn.svelte';
  import RunnerFact from '$lib/code/bots/runner/RunnerFact.svelte';
  import { STATE_WORDS } from '$lib/code/bots/words';
  import OwnCloud from '$lib/devices/own-cloud/OwnCloud.svelte';
  import { supportsExit } from '$lib/desktop/link/exit';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import ReadingDetail from '$lib/library/accounts/ReadingDetail.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import SourceAccounts from '$lib/sources/SourceAccounts.svelte';
  import ExitKeyPart from '$lib/vpn/exit-key/ExitKeyPart.svelte';
  import { exitKeyOf } from '$lib/vpn/exit-key/exit-key.svelte';
  import type { IntegrationsState } from './integrations.svelte';
  import { botsOnHub, type Integration, PROGRAMS } from './list';
  import StandingMark from './StandingMark.svelte';

  interface Props {
    integrations: IntegrationsState;
    row: Integration;
    /** False while the page is out of sight. */
    active: boolean;
    onback: () => void;
    now?: (() => Date) | undefined;
    opener?: (() => LinkOpening) | undefined;
  }

  const { integrations, row, active, onback, now, opener }: Props = $props();
  const id = $props.id();
  const hub = useHub();
  /** Vultr also rents the VPN exits of a desktop computer; a hosted hub has no VPN (R-222). */
  const exitKey = $derived(row.id === 'cloud-vultr' && supportsExit() && !hubIsHosted(hub.address.origin) ? exitKeyOf(hub.address.origin) : undefined);
  const also = $derived(exitKey === undefined ? undefined : { label: 'Also use this key for VPN exits on this computer', save: (credentials: Readonly<Record<string, string>>) => exitKey.save(credentials['api_key'] ?? '') });
  const program = $derived(row.kind === 'agent' ? PROGRAMS.find((each) => each === row.key) : undefined);
  const provider = $derived(row.kind === 'cloud' ? integrations.providers.find((each) => each.key === row.key) : undefined);
  const users = $derived(program === undefined ? [] : botsOnHub(integrations.bots.list, program));
</script>

<section aria-labelledby="{id}-name">
  <header>
    <span class="back"><FormButton reflow tone="ghost" icon="carbon:arrow-left" onclick={onback}>Back</FormButton></span>
    <BrandMark mark={row.mark} size="sm" />
    <h3 id="{id}-name" tabindex="-1">{row.name}</h3>
    <StandingMark standing={row.standing} />
  </header>
  {#if program !== undefined}
    <div class="part"><AgentSignIn bots={integrations.bots} signIns={integrations.signIns} {program} /></div>
    {#if users.length > 0}
      <div class="part">
        <h4>Used by</h4>
        <ul>{#each users as bot (bot.id)}<li>{bot.name}<span>{STATE_WORDS[bot.state]}</span></li>{/each}</ul>
        <a href={resolve('/code')}>Open Code</a>
      </div>
    {/if}
    <div class="part"><RunnerFact bots={integrations.bots} {program} /></div>
  {:else if provider !== undefined}
    <div class="part"><OwnCloud cloud={integrations.cloud} {provider} {active} {also} /></div>
    {#if exitKey !== undefined}<div class="part"><ExitKeyPart {exitKey} /></div>{/if}
  {:else if row.kind === 'reading'}
    <div class="part"><ReadingDetail reading={integrations.reading} service={row.key} {active} /></div>
  {:else}
    <div class="part"><SourceAccounts store={integrations.sources} source={row} {now} {opener} /></div>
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

  h3 {
    flex: 1;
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

  a {
    justify-self: start;
    color: var(--accent);
    font-size: var(--text-sm);
    text-underline-offset: var(--space-1);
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
