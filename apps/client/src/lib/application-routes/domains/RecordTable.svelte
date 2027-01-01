<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import RowMenu, { type RowAction } from '../panel/RowMenu.svelte';
  import TablePanel from '../panel/TablePanel.svelte';
  import type { DnsRecord } from './api';
  import { EMPTY_RECORD, RECORD_KINDS, draftOf } from './dialogs/draft';
  import type { Domain } from './grouping';
  import type { DomainsStore } from './store.svelte';

  /** The DNS records of one domain, as the provider gives them. */
  const { dns, domain, fill = false }: { dns: DomainsStore; domain: Domain; fill?: boolean } = $props();
  const read = $derived(dns.records[domain.key]);
  const kinds: readonly string[] = RECORD_KINDS;

  $effect(() => {
    void dns.readRecords(domain);
  });

  function rowActions(record: DnsRecord): RowAction[] {
    const change: RowAction = { label: 'Change', icon: 'carbon:edit', run: () => { dns.dialog = { kind: 'record', domain, draft: draftOf(record) }; } };
    const remove: RowAction = { label: 'Remove', icon: 'carbon:trash-can', danger: true, run: () => void dns.remove(domain, record) };
    return kinds.includes(record.content.kind) ? [change, remove] : [remove];
  }
</script>

<TablePanel title={domain.name} {fill} from={{ label: 'Domains', open: () => { dns.zone = null; } }}>
  {#snippet actions()}
    <FormButton icon="carbon:renew" label="Read again" busy={read?.status === 'loading'} onclick={() => void dns.readRecords(domain, true)} />
    <FormButton tone="primary" icon="carbon:add" onclick={() => { dns.dialog = { kind: 'record', domain, draft: EMPTY_RECORD }; }}>Add a record</FormButton>
  {/snippet}
  {#if read === undefined || read.status === 'loading'}
    <LoadingState label="Reading the DNS records" />
  {:else if read.status === 'failed'}
    <ErrorState message={read.problem} onRetry={() => void dns.readRecords(domain, true)} />
  {:else if read.records.length === 0}
    <EmptyState title="No records" line="This domain has no DNS record yet." />
  {:else}
    <table aria-label="DNS records of {domain.name}">
      <thead><tr><th>Type</th><th>Name</th><th>Value</th><th>Made by</th><th class="menu" aria-label="Actions"></th></tr></thead>
      <tbody>
        {#each read.records as record (record.id)}
          <tr>
            <td class="status"><span>{record.content.kind}</span></td>
            <td class="name"><span class="source">{record.content.name}</span></td>
            <td class="to value">{record.content.value}{#if record.content.proxied}<small>Visitors see an address of the provider</small>{/if}</td>
            <td class="plain">{record.madeByAnima ? 'Anima' : 'Not Anima'}</td>
            <td class="menu">{#if record.madeByAnima}<RowMenu name="{record.content.kind} {record.content.name}" actions={rowActions(record)} />{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
  {#snippet foot()}<span>Anima changes only the records it made.</span>{/snippet}
</TablePanel>
