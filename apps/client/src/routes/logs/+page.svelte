<script lang="ts">
  import { SvelteMap } from 'svelte/reactivity';
  import { page } from '$app/state';
  import { resolve } from '$app/paths';
  import Timeline from '$lib/events/Timeline.svelte';
  import { eventsApi } from '$lib/events/api';
  import { exportEvents } from '$lib/events/export';
  import { inRange, type Interval } from '$lib/events/timeline';
  import { untrack } from 'svelte';
  import { LogFeed } from '$lib/events/panel/feed.svelte';
  import LogFilters from '$lib/events/panel/LogFilters.svelte';
  import LogList from '$lib/events/panel/LogList.svelte';
  import { useHub } from '$lib/hub/context';
  import { phoneLayout } from '$lib/nav/phone/layout.svelte';
  import LogChips from './phone/LogChips.svelte';
  import LogsHead from './phone/LogsHead.svelte';
  import './phone/logs.css';

  // The logs as a page (MOB-013): the phone layout has no logs panel, so the bar opens this page.
  const now = () => new Date();
  const feed = new LogFeed(useHub(), now);
  const rows = $derived(feed.log?.rows ?? []);
  const phone = $derived(phoneLayout());

  let live = $state(true);
  const range = $derived(feed.filter.interval ?? null);
  function select(next: Interval | null) {
    if (next) live = false;
    feed.setFilter({...feed.filter,interval:next});
  }
  let id = $state<string>();
  let query = $state('');
  const events = $derived(inRange(rows,range));
  const current = $derived(events.find(row => row.id === id) ?? events[0]);
  const devices = $derived.by(() => {
    const names = new SvelteMap<string,string>();
    if (feed.filter.deviceId) names.set(feed.filter.deviceId,feed.filter.deviceId);
    for (const row of rows) if (row.deviceId) names.set(row.deviceId,row.deviceName ?? row.deviceId);
    return [...names].map(([id,name]) => ({id,name}));
  });
  const api = eventsApi(useHub());
  let exporting = $state.raw<AbortController>();
  let exported = $state(0);
  let exportError = $state('');
  $effect(() => () => exporting?.abort());
  async function download() {
    if (exporting) { exporting.abort(); return; }
    exporting = new AbortController();
    exported = 0;
    exportError = '';
    try {
      const blob = await exportEvents(api.list,{...feed.filter,text:query},now(),{signal:exporting.signal,progress:count => exported = count});
      const link = document.createElement('a');
      link.href = URL.createObjectURL(blob);
      link.download = 'events.csv';
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href),1000);
    } catch {
      if (!exporting.signal.aborted) exportError = 'Could not export all events. Try again.';
    } finally { exporting = undefined; }
  }
  $effect(() => {
    const text = query;
    const timer = setTimeout(() => { if (!phone && text !== feed.filter.text) feed.setFilter({...feed.filter,text}); },250);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    feed.follow(phone || (live && !range));
  });

  /** Only the page coming and going starts and stops the feed; a filter change goes through `setFilter`. */
  $effect(() => {
    untrack(() => {
      const deviceId = page.url.searchParams.get('device');
      const at = Number(page.url.searchParams.get('at'));
      if (deviceId && !phone) {
        const interval = at > 0 && at < 8640000000000000 - 300000 ? {start:at-300000,end:at+300000} : null;
        feed.filter = {...feed.filter,deviceId,since:'all',interval};
      }
      feed.start();
    });
    return () => {
      feed.stop();
    };
  });
</script>

<svelte:head><title>Logs – Anima.ing</title></svelte:head>

<div data-logs-page={phone ? '' : undefined}>
  {#if phone}
    <!-- One row: the chips, then the search button; the bar already says this is Logs, so the title is for screen readers. -->
    <h1 class="unseen">Logs</h1>
    <div class="phone-logs-top">
      <LogChips filter={feed.filter} onChange={(next) => { feed.setFilter(next); }} />
      <LogsHead text={feed.filter.text} onTextChange={(text) => { feed.setFilter({ ...feed.filter, text }); }} />
    </div>
  {:else}
    <div class="pagehead">
      <h1>Logs</h1>
      <input type="search" placeholder="Find an event" aria-label="Find an event" bind:value={query} />
      <button tabindex="0" type="button" onclick={() => { live = !!range || !live; if (live && range) select(null); }}>{live && !range ? 'Live' : 'Paused'} {feed.waiting.length || ''}</button>
      <button tabindex="0" type="button" disabled={!events.length && !exporting} onclick={download}>{exporting ? 'Cancel export · ' + exported : 'Export filtered events · CSV'}</button>
      {#if exportError}<span role="alert">{exportError}</span>{/if}
    </div>
    <LogFilters
      filter={feed.filter}
      {devices}
      shown={feed.log === null ? null : rows.length}
      onChange={(next) => {
        feed.setFilter({...next,interval:null});
      }}
    />
    <Timeline {rows} {range} {select} filter={feed.filter} live={live && !range} />
    {#if range && feed.log?.hasNextPage}
      <p role="status">Only loaded events are shown. {rows.length >= 500 ? 'The 500-event limit has been reached.' : feed.log?.hasNextPage ? 'Load older events for more coverage.' : ''}</p>
    {/if}
    <div class="work">
      <div><LogList {feed} {now} selection={events} active={current?.id} inspect={(next) => { id = next; live = false; }} /></div>
      {#if current}
        <aside>
          <h2>Event details</h2>
          <strong>{current.message}</strong>
          <p>{current.severity} · {current.source}</p>
          <time>{new Date(current.at).toLocaleString()}</time>
          {#if current.deviceId}
            <p><a tabindex="0" href={resolve('/devices/[id]',{id:current.deviceId})}>{current.deviceName ?? current.deviceId} →</a></p>
            <h3>Nearby on this device</h3>
            {#each events.filter(row => row.id !== current?.id && row.deviceId === current?.deviceId && Math.abs(Date.parse(row.at) - Date.parse(current.at)) <= 300000).slice(0,5) as row (row.id)}
              <button tabindex="0" type="button" onclick={() => { id = row.id; live = false; }}>{row.message}</button>
            {:else}No nearby events loaded{/each}
          {/if}
        </aside>
      {/if}
    </div>
  {/if}
  {#if phone}<LogList {feed} {now} />{/if}
</div>

<style>
  .pagehead { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  .pagehead > h1:first-child { flex: 1; }
  .pagehead button,input { background: var(--surface-raised); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-md); font: inherit; color: var(--text); }
  aside button { border: none; background: transparent; font: inherit; }
  button,a { color: var(--accent); text-align: start; cursor: pointer; }
  button,input { padding: var(--space-2); }
  .work { display: grid; gap: var(--space-4); }
  .work > div,aside { min-inline-size: 0; overflow: auto; max-block-size: 60vh; }
  aside { padding-inline: var(--space-4); border-inline-start: var(--border-thin) solid var(--border-subtle); overflow-wrap: anywhere; }
  aside button { display: block; }
  @media (min-width: 960px) { .work:has(aside) { grid-template-columns: minmax(0, 3fr) minmax(0, 1fr); } }
  .unseen {
    position: absolute;
    inline-size: var(--border-thin);
    block-size: var(--border-thin);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* The compact title of every page (PageHeader). */
  .pagehead > h1:first-child {
    margin: 0 0 var(--space-4);
    font-size: var(--text-xl);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
  }
</style>
