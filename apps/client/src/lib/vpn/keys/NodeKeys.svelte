<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { listRow } from '$lib/motion/roles/transitions';
  import type { HubResult } from '$lib/hub/hub';
  import type { BrokerState, VpnNode } from '../api';
  import type { VpnRegistration } from '../enrol/api';
  import RenewKey from './RenewKey.svelte';
  import { brokerReason, keyText, keyTone, renewable, sortedNodes } from '../picture';

  interface Props {
    hub: VpnNode;
    nodes: readonly VpnNode[];
    now: Date;
    broker: BrokerState;
    onEnrol: () => void;
    renew: (name: string) => Promise<HubResult<VpnRegistration>>;
    reasonId: string;
  }

  const { hub, nodes, now, broker, onEnrol, renew, reasonId }: Props = $props();
  const reason = $derived(brokerReason(broker));
  const rows = $derived([hub, ...sortedNodes(nodes)]);
</script>

<ul class="nodes" aria-label="VPN nodes">
  {#each rows as node, index (node.address)}
    <li class="row" transition:listRow={{ index }} aria-label={node.name}>
      <span class="name">{node.name}</span>
      <span class="role">{node.role.toLowerCase()}</span>
      <span class="address">{node.address}</span>
      <span class="key {keyTone(node.keyState)}"><span class="dot" aria-hidden="true"></span>{keyText(node, now)}</span>
      {#if node !== hub && !node.inAnima}
        <span class="strange">Not in Anima.ing</span>
      {/if}
      {#if renewable(node)}
        <RenewKey {node} {renew} {now} {reason} {reasonId} />
      {/if}
    </li>
  {/each}
</ul>
<div class="add">
  <FormButton tabindex={0} aria-disabled={reason !== null} aria-describedby={reason === null ? undefined : reasonId} onclick={() => { if (reason === null) onEnrol(); }}>Add computer</FormButton>
</div>

<style>
  .nodes {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* One line a computer: name and role, then the key's state and the address at the end. Renew adds a line. */
  .row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto;
    grid-template-areas: 'name role key address';
    gap: var(--space-1) var(--space-4);
    align-items: center;
    padding: var(--space-2) var(--space-1);
  }

  .name { grid-area: name; }
  .role { grid-area: role; }
  .key { grid-area: key; }
  .address { grid-area: address; min-inline-size: calc(var(--space-16) * 1.5); font-family: var(--font-mono); text-align: end; }

  .row > :global(.renew) {
    grid-column: 1 / -1;
  }

  @container (max-inline-size: 32rem) {
    .row {
      grid-template-columns: minmax(0, 1fr) auto;
      grid-template-areas:
        'name key'
        'role address';
    }
  }

  .add {
    padding: var(--space-2) 0;
  }

  .name {
    font-size: var(--text-md);
    line-height: var(--leading-tight);
  }

  .role,
  .address {
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }

  .key {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
  }

  .dot {
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--tone);
  }

  .up {
    --tone: var(--status-up);
  }

  .warning {
    --tone: var(--status-warning);
  }

  .down {
    --tone: var(--status-down);
  }

  .strange {
    grid-column: 1 / -1;
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }
</style>
