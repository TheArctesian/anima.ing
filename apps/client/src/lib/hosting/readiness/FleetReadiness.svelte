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
</script>

<dl aria-label="Hosting readiness" class="evidence">
  <div><dt>Monitored online</dt><dd>{online} of {store.machines.length}</dd></div>
  <div><dt>Docker readable</dt><dd>{readable}{#if reading}<span> · Still checking</span>{/if}</dd></div>
  <div><dt>Compose recently advertised</dt><dd>{advertised ?? (targets === null ? 'Reading' : 'Unavailable')}</dd></div>
</dl>

<style>
  .evidence {
    container-type: inline-size;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-3);
    margin: 0 0 var(--space-5);
  }

  .evidence > div {
    display: flex;
    flex-direction: column-reverse;
    justify-content: flex-end;
    gap: var(--space-1);
    padding: var(--space-4) var(--space-5);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--border-subtle);
  }

  dt, dd span { color: var(--text-secondary); font-size: var(--text-sm); }
  dd {
    margin: 0;
    font-size: var(--text-2xl);
    font-weight: var(--weight-medium);
    line-height: 1.2;
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  @container (max-width: 32rem) {
    .evidence > div {
      grid-column: 1 / -1;
      flex-direction: row;
      align-items: center;
      justify-content: space-between;
      gap: var(--space-2);
      padding: var(--space-2) var(--space-3);
    }

    dd { font-size: var(--text-md); text-align: end; }
  }
</style>
