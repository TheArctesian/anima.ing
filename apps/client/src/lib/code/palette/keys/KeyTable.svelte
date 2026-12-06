<script lang="ts">
  import type { KeyRule } from './keymap';
  import Kbd from '../../kit/Kbd.svelte';
  import { keyTable } from './table';
  import { keyRules, thisKeySet, type KeySet } from './web';

  interface Props {
    /** The platform and the client whose keys are written; this client's, when absent. */
    keys?: KeySet;
    rules?: readonly KeyRule[];
  }

  const { keys = thisKeySet(), rules }: Props = $props();
  const groups = $derived(keyTable(keys.mac, rules ?? keyRules(keys)));
</script>

<!-- The table of keys of the Code section: T3 Code's defaults, or the web keys in a browser, one table for each group, as T3 Code's Keybindings page lists them. -->
<div class="tables">
  {#each groups as group (group.id)}
    <table>
      <caption>{group.label}</caption>
      <thead>
        <tr>
          <th scope="col">Command</th>
          <th scope="col">Keys</th>
          <th scope="col">Where</th>
        </tr>
      </thead>
      <tbody>
        {#each group.lines as line (`${line.command}|${line.where}`)}
          <tr>
            <th scope="row">{line.label}</th>
            <td><span class="keys">{#each line.keys as keys (keys)}<Kbd {keys} />{/each}</span></td>
            <td class="where">{line.where}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/each}
</div>

<style>
  .tables {
    display: grid;
    gap: var(--space-6);
  }

  table {
    inline-size: 100%;
    border-collapse: collapse;
    font-size: var(--code-text-body, var(--text-md));
  }

  caption {
    padding-block-end: var(--space-2);
    color: var(--code-quiet-text, var(--text-secondary));
    font-size: var(--code-text-meta, var(--text-sm));
    font-weight: var(--weight-medium);
    text-align: start;
  }

  thead th {
    padding: var(--space-1) var(--space-2);
    color: var(--code-quiet-text, var(--text-secondary));
    font-size: var(--code-text-meta, var(--text-sm));
    font-weight: var(--weight-medium);
    text-align: start;
  }

  tbody tr {
    border-block-start: var(--border-thin) solid var(--code-line, var(--border-subtle));
  }

  tbody th,
  td {
    padding: var(--space-1) var(--space-2);
    block-size: var(--code-control-dense, var(--control-sm));
    font-weight: var(--weight-regular);
    text-align: start;
    vertical-align: middle;
  }

  tbody th {
    color: var(--text);
  }

  .keys {
    display: inline-flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .where {
    color: var(--code-quiet-text, var(--text-secondary));
    font-size: var(--code-text-meta, var(--text-sm));
  }
</style>
