<script lang="ts">
  import CodeIcon from '../../../icons/CodeIcon.svelte';
  import { sizeWords } from '../../../composer/attachments/attach';
  import type { Attachments } from './attachments.svelte';

  const { files, disabled, problem }: { files: Attachments; disabled: boolean; problem: string } = $props();
</script>

{#if files.items.length || files.reading || problem}
  <div class="files">
    {#if files.items.length}
      <ul>
        {#each files.items as item (item)}
          <li>
            <CodeIcon name={item.image ? 'image' : 'file-text'} />
            <bdi title={item.name}>{item.name}</bdi>
            <span>{sizeWords(item.size)}</span>
            <button type="button" {disabled} aria-label={'Remove ' + item.name} onclick={() => { files.items = files.items.filter((file) => file !== item); }}><CodeIcon name="x" /></button>
          </li>
        {/each}
      </ul>
      <p>Files go with this message only. Chat saves text.</p>
    {/if}
    {#if files.reading}<p role="status">Reading files locally…</p>{/if}
    {#if problem}
      <div class="problem">
        <p role="alert">{problem}</p>
        {#if files.problem}<button type="button" aria-label="Dismiss file error" onclick={() => { files.problem = ''; }}><CodeIcon name="x" /></button>{/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .files {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-block-size: 10rem;
    padding: var(--space-3) var(--code-composer-pad-inline) 0;
    overflow: auto;
    color: var(--text-secondary);
    font-size: var(--code-text-meta);
    overflow-wrap: anywhere;
  }

  @container conversation (height < 32rem) {
    .files {
      gap: var(--space-1);
      padding-block-start: var(--space-1);
    }
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    overflow: auto;
    list-style: none;
  }

  li {
    display: flex;
    box-sizing: border-box;
    min-inline-size: 0;
    gap: var(--space-2);
    align-items: center;
    max-inline-size: 100%;
    padding: var(--space-1) var(--space-1) var(--space-1) var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-base);
  }

  bdi {
    max-inline-size: 16rem;
    overflow: hidden;
    color: var(--text);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  li span { flex: none; }

  button {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    inline-size: var(--space-6);
    block-size: var(--space-6);
    padding: 0;
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: inherit;
    cursor: pointer;
  }

  @media (any-pointer: coarse), (width < 40rem) {
    .files { max-block-size: 14rem; }

    button {
      inline-size: var(--target-min-touch);
      block-size: var(--target-min-touch);
    }
  }

  button:hover:not(:disabled) {
    background: var(--surface-hover);
    color: var(--text);
  }

  button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }

  .problem {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    justify-content: space-between;
  }

  p { margin: 0; }
  [role='alert'] { color: var(--status-down-text); }
</style>
