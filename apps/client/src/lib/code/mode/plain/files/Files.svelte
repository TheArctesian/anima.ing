<script lang="ts">
  import { tick } from 'svelte';
  import CodeIcon from '../../../icons/CodeIcon.svelte';
  import { sizeWords } from '../../../composer/attachments/attach';
  import type { Attachments } from './attachments.svelte';

  const { files, disabled, problem, focusMessage }: {
    files: Attachments;
    disabled: boolean;
    problem: string;
    focusMessage: () => void;
  } = $props();
  let tray = $state<HTMLDivElement>();

  /** Return keyboard focus to the next control, the previous one at the end, or the draft when the tray closes. */
  async function remove(event: MouseEvent, index?: number): Promise<void> {
    const keyboard = event.detail === 0 && document.activeElement === event.currentTarget;
    if (index === undefined) files.problem = '';
    else files.items = files.items.filter((_, at) => at !== index);
    if (!keyboard) return;
    await tick();
    if (document.activeElement !== document.body) return;
    const controls = tray?.querySelectorAll<HTMLButtonElement>('button:enabled');
    if (controls?.length) controls[Math.min(index ?? controls.length, controls.length - 1)]?.focus();
    else focusMessage();
  }
</script>

{#if files.items.length || files.reading || problem}
  <div class="files" bind:this={tray}>
    {#if files.items.length}
      <ul>
        {#each files.items as item, index (item)}
          <li>
            <CodeIcon name={item.image ? 'image' : 'file-text'} />
            <bdi title={item.name}>{item.name}</bdi>
            <span>{sizeWords(item.size)}</span>
            <button type="button" {disabled} aria-label={'Remove ' + item.name} onclick={(event) => void remove(event, index)}><CodeIcon name="x" /></button>
          </li>
        {/each}
      </ul>
      <p>Files go with this message only. Chat saves text.</p>
    {/if}
    {#if files.reading}<p role="status">Reading files locally…</p>{/if}
    {#if problem}
      <div class="problem">
        <!-- Dismiss only clears the file reader error. Show it before any remaining model or size constraint. -->
        <p role="alert">{files.problem || problem}</p>
        {#if files.problem}<button type="button" aria-label="Dismiss file error" onclick={(event) => void remove(event)}><CodeIcon name="x" /></button>{/if}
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
