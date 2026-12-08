<script lang="ts">
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { listRow } from '$lib/motion/roles/transitions';
  import { press } from '$lib/motion/roles/press';
  import type { HubResult } from '$lib/hub/hub';
  import type { BrokerState, SitePath } from '../api';
  import ApproveRoute from './ApproveRoute.svelte';
  import { brokerReason, pathLabel, stateLabel } from '../picture';

  interface Props {
    sites: readonly SitePath[];
    broker: BrokerState;
    onEnrol: (siteId: string) => void;
    approve: (siteId: string) => Promise<HubResult<unknown>>;
    reasonId: string;
  }

  const { sites, broker, onEnrol, approve, reasonId }: Props = $props();
  const reason = $derived(brokerReason(broker));

  const TONES = { SERVING: 'up', OFFLINE: 'down', NO_ROUTER: 'unknown' } as const;
</script>

<ul class="sites" aria-label="Sites">
  {#each sites as entry, index (entry.site.id)}
    <li class="row" transition:listRow={{ index }} aria-label={entry.site.name}>
      <span class="name">{entry.site.name}</span>
      <span class="subnet">{entry.site.subnet}</span>
      <span class="state {TONES[entry.state]}"><span class="dot" aria-hidden="true"></span>{stateLabel(entry.state)}</span>
      <span class="path">{pathLabel(entry.path, entry.relayRegion)}</span>
      {#if entry.state === 'SERVING' && !entry.hasPingCheck}
        {#if entry.router?.device}
          <a class="hint" href="{resolve('/devices')}/{encodeURIComponent(entry.router.device.id)}?tab=checks" tabindex="0" {@attach press()}>Add ping check</a>
        {:else}
          <span class="hint">The router is not a device in Anima.ing</span>
        {/if}
      {/if}
      {#if entry.waitingRouter !== null}
        <div class="action">
          <ApproveRoute site={entry.site} router={entry.waitingRouter} {approve} {reason} {reasonId} />
        </div>
      {:else if entry.state === 'NO_ROUTER'}
        <span class="action">
          <FormButton tabindex={0} aria-disabled={reason !== null} aria-describedby={reason === null ? undefined : reasonId} tone="ghost" onclick={() => { if (reason === null) onEnrol(entry.site.id); }}>Add router</FormButton>
        </span>
      {/if}
    </li>
  {/each}
</ul>

<style>
  .sites {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* One line a site: name and subnet, then state, path and action at the end. A hint or a waiting route adds a line. */
  .row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto auto;
    grid-template-areas: 'name subnet state path action';
    gap: var(--space-1) var(--space-4);
    align-items: center;
    padding: var(--space-2) var(--space-1);
  }

  .name { grid-area: name; }
  .subnet { grid-area: subnet; }
  .state { grid-area: state; }
  .path { grid-area: path; min-inline-size: calc(var(--space-16) * 1.25); text-align: end; }

  @container (max-inline-size: 32rem) {
    .row {
      grid-template-columns: minmax(0, 1fr) auto auto;
      grid-template-areas:
        'name state action'
        'subnet path action';
    }
  }

  .name {
    font-size: var(--text-md);
    line-height: var(--leading-tight);
  }

  .subnet,
  .path {
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }

  .state {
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

  .down {
    --tone: var(--status-down);
  }

  .unknown {
    --tone: var(--status-unknown);
  }

  span.action {
    grid-area: action;
  }

  /* A waiting route has its sentence and its status line, so it takes a line of its own under the site. */
  div.action {
    grid-column: 1 / -1;
    justify-self: stretch;
  }

  .hint {
    grid-column: 1 / -1;
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }

  a.hint {
    display: inline-flex;
    align-items: center;
    justify-self: start;
    min-block-size: var(--target-min-desktop);
    color: var(--accent);
  }

  a.hint:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
