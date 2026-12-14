<script lang="ts">
  import { changedFiles, total } from '../../panel/diff/patch';
  import type { PendingRequest } from '../transcript.svelte';

  const { request }: { request: PendingRequest } = $props();
</script>

<div class="request">
  <h3>{request.title}</h3>
  {#if request.subject !== ''}<pre>{request.subject}</pre>{/if}
  {#if request.diff !== ''}
    {@const files = changedFiles(request.diff)}
    {@const counts = total(files)}
    <details>
      <summary>View changes{#if files.length} · +{counts.additions} −{counts.deletions}{/if}</summary>
      {#each files as file (file)}
        <details>
          <summary>{file.path} · +{file.additions} −{file.deletions}</summary>
          <pre>{file.patch}</pre>
        </details>
      {/each}
      {#if files.length}
        <details><summary>Full patch</summary><pre>{request.diff}</pre></details>
      {:else}
        <pre>{request.diff}</pre>
      {/if}
    </details>
  {/if}
</div>

<style>
  h3 { margin: 0 0 var(--space-2); font-size: var(--text-sm); font-weight: var(--weight-medium); }
  summary { min-block-size: var(--target-min-touch); overflow-wrap: anywhere; }
  .request {
    margin-block-start: var(--space-3);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  pre {
    margin: var(--space-2) 0;
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

</style>
