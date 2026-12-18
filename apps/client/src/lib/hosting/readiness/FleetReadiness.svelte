<script lang="ts">
  import type { MachineStore } from '../machines/store.svelte';

  const { store }: { store: MachineStore } = $props();
  const online = $derived(store.machines.filter((machine) => machine.state === 'UP').length);
  const readable = $derived(store.machines.filter((machine) => !machine.androidNode && store.tallies[machine.id]?.applications.kind === 'counted').length);
  const reading = $derived(store.machines.some((machine) => !machine.androidNode && store.tallies[machine.id]?.applications.kind === 'reading'));
  const targets = $derived(store.targets);
  const advertised = $derived.by(() => {
    if (targets === null || !targets.ok) return null;
    const allowed = new Set(targets.value.map((target) => target.id));
    return store.machines.filter((machine) => allowed.has(machine.id)).length;
  });
  const applications = $derived(store.machines.reduce((sum, machine) => {
    const tally = store.tallies[machine.id]?.applications;
    return sum + (tally?.kind === 'counted' ? tally.count : 0);
  }, 0));
  const complete = $derived(store.machines.every((machine) => store.tallies[machine.id]?.applications.kind === 'counted'));
</script>

<div class="summary">
  <dl aria-label="Hosting readiness" class="evidence">
    <div><dt>Monitored online</dt><dd>{online} of {store.machines.length}</dd></div>
    <div><dt>Docker readable</dt><dd>{readable}{#if reading}<span> · Still checking</span>{/if}</dd></div>
    <div><dt>Compose recently advertised</dt><dd>{advertised ?? (targets === null ? 'Reading' : 'Unavailable')}</dd></div>
  </dl>

  {#if complete || applications > 0}
    <span><b>{applications}</b> {applications === 1 ? 'application' : 'applications'}{complete ? '' : ' observed'}</span>
  {/if}
</div>

<style>
  .summary, dl, dl div, .summary span {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-2) var(--space-5);
    margin: 0;
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }
  dl div { flex-direction: row-reverse; }
  dl div, .summary span { gap: var(--space-1) var(--space-2); }
  dd, b {
    margin: 0;
    font-size: var(--text-lg);
    color: var(--text);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
  }
  dd span { font-size: var(--text-sm); }
</style>
