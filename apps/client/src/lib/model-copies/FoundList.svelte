<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { foundGroups, type FoundRow } from './found';
  import { SCAN_LABEL } from './scans.svelte';
  import type { CopiesStore } from './store.svelte';

  /**
   * PULL-012, R-444, below the copies of Hosting > Models: the models that each machine found where Ollama, LM Studio,
   * the Hugging Face cache or a folder of its settings keeps them, with no copy that uses them. Use asks the machine to
   * read each file and keep its SHA-256; it never writes in that folder. Find models asks each machine to read again.
   */
  const { store }: { store: CopiesStore } = $props();

  const groups = $derived(foundGroups(store.found, store.machine));
  const instance = $props.id();
  const scans = $derived(store.scans);
  let using = $state('');

  $effect(() => void scans.loadTargets());

  async function use(row: FoundRow): Promise<void> {
    using = row.key;
    await store.use(row.model);
    using = '';
  }
</script>

{#if store.status !== 'failed'}
  <section aria-labelledby={`${instance}-found`}>
    <header class="bar">
      <h2 id={`${instance}-found`}>Found on the machines</h2>
      <div class="actions">
        <Select aria-label="Scan machine" bind:value={scans.selected} disabled={scans.choosing || scans.starting || scans.tracking || scans.paused}>
          <option value="">All machines</option>
          {#each scans.targets as machine (machine.id)}<option value={machine.id}>{machine.name}</option>{/each}
        </Select>
        {#if scans.paused}
          <FormButton size="sm" icon="carbon:renew" onclick={() => scans.resume()}>Check scan status</FormButton>
        {:else}
          <FormButton size="sm" icon="carbon:search" busy={scans.starting || scans.tracking} disabled={scans.choosing || scans.targets.length === 0} onclick={() => void scans.start()}>Find models</FormButton>
        {/if}
      </div>
    </header>
    <p class="note">Scan the folders allowed on each machine. Using a model in place reads its files where they already live and records a reference. The source files stay in their original folders.</p>
    {#if scans.problem !== ''}
      <p class="failure" role="alert">{scans.problem} <FormButton size="sm" onclick={() => void scans.loadTargets()}>Read machines again</FormButton></p>
    {/if}
    {#if scans.runs.length > 0}
      <ul class="scans" aria-label="Model scans" aria-live="polite">
        {#each scans.runs as scan (scan.machine.id)}
          <li><span>{scan.machine.name}</span> <strong>{SCAN_LABEL[scan.state]}</strong>
            {#if scan.id !== null}<code>{scan.id}</code>{/if}
            {#if scan.problem !== undefined}<span class="failure">{scan.problem}</span>{/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if scans.paused}<p class="note" role="status">A scan is still open. Check its status to continue.</p>{/if}
    {#if store.refusal !== ''}<p class="failure" role="alert">{store.refusal}</p>{/if}
    {#if store.status === 'ready' && groups.length === 0}
      <p class="empty">The latest reports contain no unused models.</p>
    {:else}
      <table>
        <caption>The models that each machine found</caption>
        <thead>
          <tr><th scope="col">Model</th><th scope="col"><span class="hidden">Use</span></th></tr>
        </thead>
        {#each groups as group (group.id)}
          <tbody>
            <tr class="group"><th scope="rowgroup" colspan="2">{group.name}</th></tr>
            {#each group.rows as row (row.key)}
              <tr>
                <th scope="row"><span class="name">{row.name}</span> <span class="sub">{row.what}</span></th>
                <td class="action">
                  {#if row.usable}
                    <FormButton size="sm" tone="ghost" busy={using === row.key} aria-label="Use {row.name} on {group.name} where it is" onclick={() => void use(row)}>Use in place</FormButton>
                  {:else}
                    <span class="sub">GGUF required</span>
                  {/if}
                </td>
              </tr>
            {/each}
          </tbody>
        {/each}
      </table>
    {/if}
  </section>
{/if}

<style>
  section {
    margin-block-start: var(--space-6);
  }

  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  h2 {
    margin: 0;
    color: var(--text);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-inline-start: auto;
  }

  .scans {
    display: grid;
    gap: var(--space-1);
    margin: var(--space-3) 0 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    list-style: none;
  }

  .scans li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-3);
  }

  .scans strong {
    color: var(--text);
    font-weight: var(--weight-medium);
  }

  .scans code {
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    overflow-wrap: anywhere;
  }

  .note,
  .empty {
    margin: var(--space-2) 0 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
  }

  .failure {
    margin: var(--space-2) 0 0;
    color: var(--status-down);
    font-size: var(--text-sm);
  }

  table {
    inline-size: 100%;
    table-layout: fixed;
    margin-block-start: var(--space-3);
    border-collapse: separate;
    border-spacing: 0;
    color: var(--text);
    font-size: var(--text-sm);
  }

  caption,
  .hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  th,
  td {
    box-sizing: border-box;
    padding: var(--space-2) var(--space-3);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    font-weight: var(--weight-regular);
    text-align: start;
    vertical-align: middle;
  }

  thead th {
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
  }

  thead th:nth-child(2) {
    inline-size: calc(var(--control-lg) * 3);
  }

  .action {
    text-align: end;
    white-space: nowrap;
  }

  .group th {
    background: var(--surface-sunken);
    color: var(--text);
    font-weight: var(--weight-medium);
  }

  .name {
    font-family: var(--font-mono);
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }

  .sub {
    display: block;
    color: var(--text-secondary);
  }
</style>
