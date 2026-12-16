<script lang="ts">
  import Switch from '$lib/forms/switch/Switch.svelte';
  import type { CatalogueEntry } from '../api';
  import { SHELL_REASON, enumWords, machineTest, markWords, partState, protocolWords, reviewFact, tierFact } from '../entry';

  const { entry }: { entry: CatalogueEntry } = $props();
</script>

<details>
  <summary>Recipe details and image digests</summary>
  <dl class="facts">
    <dt>Tier</dt><dd>{tierFact(entry)}</dd>
    {#if reviewFact(entry) !== null}<dt>Reviewed</dt><dd>{reviewFact(entry)}</dd>{/if}
    <dt>Class</dt><dd>{enumWords(entry.class)}{#if entry.class === 'SHELL'}. {SHELL_REASON}{/if}</dd>
    {#if entry.kind !== 'APPLICATION'}<dt>Kind</dt><dd>{enumWords(entry.kind)}</dd>{/if}
    <dt>Version</dt><dd class="mono">{entry.version}</dd>
    <dt>Author</dt><dd>{entry.author}</dd>
    <dt>Tags</dt><dd>{entry.tags.join(', ') || 'None listed'}</dd>
    <dt>Streams</dt>
    <dd>
      {#each entry.streams as stream (stream.port)}
        <span class="part"><span class="mono">{stream.port}</span>{protocolWords(stream.protocols)}</span>
      {:else}<span class="none">None</span>{/each}
    </dd>
    <dt>Optional parts</dt>
    <dd>
      {#each entry.optionalParts as part (part.path)}
        <span class="part">
          <span class="mono">{part.path}</span>
          <label class="state"><Switch checked={part.on} disabled label="{part.path}: {partState(part)}" /><span aria-hidden="true">{partState(part)}</span></label>
          {#if part.needsMachineSetting}<span class="mark">Needs machine setting</span>{/if}
        </span>
      {:else}<span class="none">None</span>{/each}
    </dd>
    <dt>Machine test</dt><dd>{machineTest(entry)}</dd>
    <dt>Images pinned</dt><dd>{entry.pinned}</dd>
    <dt>Image digests</dt>
    <dd>
      {#each entry.digests as digest (digest)}
        <code class="digest">{digest}</code>
      {:else}<span class="none">None listed</span>{/each}
    </dd>
    <dt>Marks</dt><dd>{markWords(entry)}</dd>
    <dt>Variables</dt><dd class="mono">{entry.environmentVariables.join(', ') || 'None listed'}</dd>
    <dt>Documentation</dt>
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- an https:// address of the recipe, outside the application -->
    <dd><a href={entry.documentationUrl} target="_blank" rel="noopener noreferrer">{entry.documentationUrl}</a></dd>
  </dl>
</details>
<details>
  <summary>Compose file</summary>
  <pre class="file">{entry.composeFile}</pre>
</details>

<style>
  details {
    min-inline-size: 0;
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  summary {
    padding-block: var(--space-3);
    color: var(--text);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
    cursor: pointer;
  }

  .digest {
    display: block;
    overflow-wrap: anywhere;
  }

  .facts {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-1) var(--space-4);
    margin: 0;
    font-size: var(--text-sm);
  }

  dt {
    color: var(--text-secondary);
  }

  dd {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    overflow-wrap: anywhere;
    color: var(--text);
  }

  .part,
  .state {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .state {
    color: var(--text-secondary);
  }

  .none {
    color: var(--text-secondary);
  }

  /* A neutral mark: the tier, the class and a needed setting are not a status (5.1.2). */
  .mark {
    flex: none;
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-pill);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    white-space: nowrap;
  }

  .mono,
  .file {
    font-family: var(--font-mono);
  }

  .file {
    margin: 0;
    padding: var(--space-3);
    overflow: auto;
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
    color: var(--text);
    font-size: var(--text-sm);
  }
  @container (max-width: 24rem) {
    .facts {
      grid-template-columns: minmax(0, 1fr);
    }

    dt {
      margin-block-start: var(--space-2);
    }
  }
</style>
