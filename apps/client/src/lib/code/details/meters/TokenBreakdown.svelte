<script lang="ts">
  import { reportedCount, type CountedUsage, type ReportedCount } from './thread-usage';

  const { usage, title }: { usage: CountedUsage; title: string } = $props();

  const buckets = [
    ['Uncached input', 'uncached'],
    ['Cache reads', 'read'],
    ['Cache writes', 'write'],
    ['Output', 'output'],
  ] as const;

  function shown({ total, measured }: ReportedCount): string {
    if (measured === 0) return 'Unavailable';
    const count = total.toLocaleString();
    return measured === usage.visible ? count : `${count} from ${measured} of ${usage.visible}`;
  }
</script>

<details>
  <summary>{title}</summary>
  <dl>
    {#each buckets as [label, metric] (metric)}
      <div><dt>{label}</dt><dd>{shown(reportedCount(usage, metric))}</dd></div>
    {/each}
  </dl>
</details>

<style>
  details {
    margin: 0;
    padding-inline: var(--space-2);
    font-size: var(--code-text-meta);
  }

  dl {
    margin: 0;
  }

  dl > div {
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
    padding-block: var(--space-1);
  }

  dd {
    flex: none;
    margin: 0;
    font-variant-numeric: tabular-nums;
  }
</style>
