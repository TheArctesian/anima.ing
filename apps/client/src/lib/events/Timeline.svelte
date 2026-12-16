<script lang="ts">
  import { EVENT_COUNTS, type LogEvent } from './api';
  import { useHub } from '$lib/hub/context';
  import { eventVariables, type LogFilter } from './log';
  import { histogram, type Interval } from './timeline';

  const { rows, range, select, filter, live }: {filter:LogFilter;live:boolean;rows: readonly LogEvent[]; range: Interval | null; select: (range: Interval | null) => void} = $props();
  const hub = useHub();
  let counts = $state.raw<ReturnType<typeof histogram> | null>(null);
  const bins = $derived(counts ?? histogram(rows));
  $effect(() => {
    const current = filter;
    const follow = live;
    counts = null;
    let stopped = false;
    let timer:ReturnType<typeof setTimeout>;
    async function load() {
      const {filter:input} = eventVariables(current,new Date());
      const result = await hub.request(EVENT_COUNTS,{filter:input ?? null}).catch(() => null);
      if (stopped) return;
      const values = result?.ok ? result.value.events.timeline : null;
      counts = values?.map(bin => ({start:Date.parse(bin.start),end:Date.parse(bin.end),
        ERROR:bin.error,WARNING:bin.warning,INFO:bin.info,total:bin.error + bin.warning + bin.info})) ?? null;
      if (follow) timer = setTimeout(() => void load(),15000);
    }
    void load();
    return () => { stopped=true; clearTimeout(timer); };
  });
  const peak = $derived(Math.max(1,...bins.map(b => b.total)));
  let anchor = $state<Interval | null>(null);
  const label = (at: number) => new Date(at).toLocaleString(undefined, {dateStyle:'short', timeStyle:'long'});
  function choose(bin: Interval) {
    select({start: Math.min(anchor?.start ?? bin.start,bin.start),end: Math.max(anchor?.end ?? bin.end,bin.end)});
    anchor = null;
  }
</script>
<svelte:window onpointerup={() => anchor = null} onpointercancel={() => anchor = null} />
{#if bins.length}
  <div class="bars" role="group" aria-label={counts ? "Events by time" : "Loaded events by time"}>
    {#each bins as bin (bin.start)}
      {@const summary = label(bin.start) + ' · ' + String(bin.ERROR) + ' errors · ' + String(bin.WARNING) + ' warnings · ' + String(bin.INFO) + ' info'}
      <button tabindex={bin.total > 0 ? 0 : -1} type="button" title={summary} aria-label={summary}
        class:dim={range && (bin.end <= range.start || bin.start >= range.end)}
        onpointerdown={() => anchor = bin} onpointerup={() => choose(bin)}
        onclick={(event) => { if (event.detail === 0) choose(bin); }}>
        {#each ['ERROR','WARNING','INFO'] as severity (severity)}
          <span class={severity} style:height={String(100 * bin[severity as LogEvent['severity']] / peak) + '%'}></span>
        {/each}
      </button>
    {/each}
  </div>
  <div class="axis"><span>{counts ? bins.reduce((sum,b) => sum + b.total,0) + " events" : "Loaded events only"}</span><span>{label(bins[0]?.start ?? 0)}</span><span>{label(bins.at(-1)?.end ?? 0)}</span></div>
{/if}
{#if range}
  <button tabindex="0" type="button" onclick={() => select(null)}>{label(range.start)} – {label(range.end)} · Clear interval</button>
{/if}
<style>
  .bars,.axis { display: flex; justify-content: space-between; gap: var(--border-thin); }
  .bars { block-size: calc(var(--space-16) * 1.5); border-block-end: var(--border-thin) solid var(--border-subtle); }
  button { background: transparent; border: none; font: inherit; color: var(--accent); cursor: pointer; }
  .bars button { align-items: stretch; flex: 1; display: flex; flex-direction: column; justify-content: flex-end; min-inline-size: 0; padding: 0; }
  .bars button:hover,.bars button:focus-visible { background: var(--surface-raised); }
  .dim { opacity: var(--opacity-disabled); }
  .INFO { background: var(--accent); }
  .ERROR { background: var(--status-down); }
  .WARNING { background: var(--status-degraded); }
  .axis { font-size: var(--text-xs); color: var(--text-secondary); padding-block: var(--space-2); }
</style>
