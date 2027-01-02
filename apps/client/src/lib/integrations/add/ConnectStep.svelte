<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import AgentSignIn from '$lib/code/bots/runner/AgentSignIn.svelte';
  import ConnectAccount from '$lib/devices/own-cloud/accounts/ConnectAccount.svelte';
  import ConnectReading from '$lib/library/accounts/ConnectReading.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import ConnectSource from '$lib/sources/ConnectSource.svelte';
  import AccountConnect from '../agents/AccountConnect.svelte';
  import { onArrival } from '../detail/arrival.svelte';
  import type { IntegrationsState } from '../integrations.svelte';
  import type { Integration } from '../list';
  import ConnectModels from '../model-providers/ConnectModels.svelte';
  import { knownProvider } from '../model-providers/known';
  import { type Begun, programOf } from './ways';

  interface Props {
    integrations: IntegrationsState;
    row: Integration;
    begun: Begun;
    also: ComponentProps<typeof ConnectAccount>['also'];
    opener?: (() => LinkOpening) | undefined;
    /** The hub has the new account. A cloud gives its ID, for the first server (CVM-035). */
    onconnected: (account?: string) => void;
  }

  const { integrations, row, begun, also, opener, onconnected }: Props = $props();
  const program = $derived(programOf(row));
  const provider = $derived(row.kind === 'cloud' ? integrations.providers.find((each) => each.key === row.key) : undefined);
  const service = $derived(row.kind === 'model' ? knownProvider(row.key) : undefined);
  let told = false;
  let made: string | undefined;

  function tell(): void {
    if (told) return;
    told = true;
    onconnected(made);
  }

  // The hub tells of a new source or reading account by itself, also when a different window finished it.
  onArrival(() => integrations.accountsOf(row), tell);
</script>

<!-- One way in for each integration; the other ways stand one line below it (IT-9). -->
{#if program !== undefined && integrations.accounts !== undefined}
  <AccountConnect accounts={integrations.accounts} bots={integrations.bots} {program} begun={begun.visit} {opener} />
{:else if program !== undefined}
  <AgentSignIn bots={integrations.bots} signIns={integrations.signIns} {program} begun={begun.visit} {opener} onsigned={tell} />
{:else if provider !== undefined}
  <ConnectAccount api={integrations.cloud.api} {provider} {also} replaces={null} ondone={(account) => { made = account; void integrations.cloud.load().then(tell); }} />
{:else if service !== undefined}
  <ConnectModels providers={integrations.models} {service} />
{:else if row.kind === 'reading'}
  <ConnectReading reading={integrations.reading} service={row.key} />
{:else}
  <ConnectSource store={integrations.sources} source={row} {opener} begun={begun.opening} />
{/if}
