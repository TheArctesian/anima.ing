<script lang="ts">
  import type { MachineStore } from '../machines/store.svelte';

  const { store }: { store: MachineStore } = $props();
  const online = $derived(store.machines.filter((machine) => machine.state === 'UP').length);
  const readable = $derived(store.machines.filter((machine) => store.tallies[machine.id]?.applications.kind === 'counted').length);
  const reading = $derived(store.machines.some((machine) => store.tallies[machine.id]?.applications.kind === 'reading'));
  const targets = $derived(store.targets);
  const advertised = $derived.by(() => {
    if (targets === null || !targets.ok) return null;
    const allowed = new Set(targets.value.map((target) => target.id));
    return store.machines.filter((machine) => allowed.has(machine.id)).length;
  });
</script>

<dl aria-label="Hosting readiness" class="evidence">
  <div><dt>Monitored online</dt><dd>{online} of {store.machines.length}</dd></div>
  <div><dt>Docker readable</dt><dd>{readable}{#if reading}<span> · Still checking</span>{/if}</dd></div>
  <div><dt>Compose recently advertised</dt><dd>{advertised ?? (targets === null ? 'Reading' : 'Unavailable')}</dd></div>
</dl>

<style>
  .evidence {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    margin: var(--space-3) 0;
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
  }

  .evidence > div { padding: var(--space-3) var(--space-4); }
  .evidence > div + div { border-inline-start: var(--border-thin) solid var(--border-subtle); }
  dt, dd span { color: var(--text-secondary); font-size: var(--text-sm); }
  dd { margin: var(--space-1) 0 0; font-weight: var(--weight-medium); }

  @media (max-width: 39.99rem) {
    .evidence { grid-template-columns: 1fr; }
    .evidence > div + div { border-inline-start: 0; border-block-start: var(--border-thin) solid var(--border-subtle); }
  }
</style>
