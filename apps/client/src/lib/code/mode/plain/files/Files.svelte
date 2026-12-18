<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { sizeWords } from '../../../composer/attachments/attach';
  import type { Attachments } from './attachments.svelte';

  const { files, disabled, problem }: { files: Attachments; disabled: boolean; problem: string } = $props();
  let picker: HTMLInputElement;

  function choose(): void {
    void files.attach(Array.from(picker.files ?? []));
    picker.value = '';
  }
</script>

{#if files.items.length || files.reading || problem}
  <div class="files">
    {#each files.items as item (item)}
      <div>
        <bdi>{item.name}</bdi> · {sizeWords(item.size)}
        <FormButton size="sm" tone="ghost" {disabled} aria-label={'Remove ' + item.name} onclick={() => { files.items = files.items.filter((file) => file !== item); }}>Remove</FormButton>
      </div>
    {/each}
    {#if files.reading}<p role="status">Reading files locally…</p>{/if}
    {#if problem}
      <p role="alert">{problem}</p>
      {#if files.problem}<FormButton size="sm" onclick={() => { files.problem = ''; }}>Dismiss file error</FormButton>{/if}
    {/if}
    {#if files.items.length}<p>Files go to the model with this message only. Chat keeps the prompt and reply.</p>{/if}
  </div>
{/if}
<div class="attach">
  <input type="file" hidden multiple bind:this={picker} onchange={choose} disabled={disabled || files.reading} />
  <FormButton size="sm" disabled={disabled || files.reading} onclick={() => picker.click()}>Attach files</FormButton>
</div>

<style>
  .attach { margin-inline-end: auto; }
  .files {
    flex-basis: 100%;
    max-block-size: 10rem;
    overflow: auto;
    overflow-wrap: anywhere;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
  p { margin: 0; }
  [role='alert'] { color: var(--status-down-text); }
</style>
