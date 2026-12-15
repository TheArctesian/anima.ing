<script lang="ts">
  import type { RecordVersion } from './declaration';
  import { exitPolicy, exitSummary } from './exit';

  const { services }: { services: RecordVersion['services'] } = $props();
  const mixed = $derived(new Set(services.map((row) => exitPolicy(row.restartPolicy))).size > 1);
</script>

<div class="behavior">
  <section aria-label="Container exit">
    <strong>Container exit{mixed ? ' · Policies vary by service' : ''}</strong>
    <p>{exitSummary(services)}</p>
    <dl>
      {#each services as service (service.service)}
        <div><dt>{service.service}</dt><dd>{exitPolicy(service.restartPolicy)}</dd></div>
      {/each}
    </dl>
  </section>
  <section aria-label="Health checks">
    <strong>Health checks</strong>
    <p>A failed health check alone does not trigger a restart.</p>
    <p>The default downtime threshold of <strong>15 minutes</strong> is informational only. Anima does not automatically roll back the app or move it to another machine.</p>
  </section>
</div>

<style>
  .behavior {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-16) * 5)), 1fr));
    gap: var(--space-3) var(--space-6);
    padding-block: var(--space-3);
    border-block: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  section, dl {
    display: grid;
    align-content: start;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  dl, p, dd {
    margin: 0;
  }

  dl {
    margin-block-start: var(--space-1);
  }

  dl div {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    column-gap: var(--space-2);
  }

  p {
    color: var(--text-secondary);
  }

  dt {
    font-family: var(--font-mono);
  }

  strong {
    font-weight: var(--weight-medium);
  }
</style>
