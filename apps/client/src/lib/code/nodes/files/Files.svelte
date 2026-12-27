<script lang="ts">
  import { tick } from 'svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { sizeWords } from '../../composer/attachments/attach';
  import { shownName } from '../../composer/run/shown-name';
  import type { DraftFiles } from './selection.svelte';
  const { draft, locked = false, inline = false }: { inline?: boolean; draft: DraftFiles; locked?: boolean } = $props();
  let picker = $state<HTMLInputElement>();
  let photos = $state<HTMLInputElement>();
  let camera = $state<HTMLInputElement>();
  let expanded = $state(false);
  function select(input: HTMLInputElement) {
    if (!locked) draft.add(input.files);
    input.value = '';
    expanded = false;
  }

  async function remove(event: MouseEvent, index: number): Promise<void> {
    const button = event.currentTarget;
    const keyboard = event.detail === 0 && button instanceof HTMLButtonElement && document.activeElement === button;
    const form = keyboard ? button.form : null;
    draft.remove(index);
    if (!form) return;
    await tick();
    // Index-keyed buttons keep focus unless the last button was removed.
    if (document.activeElement !== document.body) return;
    const remaining = form.querySelectorAll<HTMLButtonElement>('.files button.file:enabled');
    const target = remaining[Math.min(index, remaining.length - 1)] ?? form.querySelector('textarea');
    target?.focus();
  }
</script>

<div class="files" class:inline>
  <button type="button" aria-label="Add attachment" aria-expanded={expanded} disabled={locked} onclick={() => { expanded = !expanded; }}>
    <CodeIcon name="paperclip" size="lg" />
  </button>
  {#if expanded || draft.files.length || draft.warning}
  <div class="choices">
  {#if expanded}
    <input hidden type="file" multiple bind:this={picker} onchange={(event) => select(event.currentTarget)} />
    <input hidden type="file" multiple accept="image/*" bind:this={photos} onchange={(event) => select(event.currentTarget)} />
    <input hidden type="file" accept="image/*" capture="environment" bind:this={camera} onchange={(event) => select(event.currentTarget)} />
    <button type="button" disabled={locked} onclick={() => photos?.click()}>Photos</button>
    <button type="button" disabled={locked} onclick={() => camera?.click()}>Camera</button>
    <button type="button" disabled={locked} onclick={() => picker?.click()}>Files</button>
  {/if}
  {#each draft.files as file, index (index)}
    <button class="file" type="button" disabled={locked} aria-label={'Remove ' + shownName(file.name)} onclick={(event) => void remove(event, index)}>
      <span>{shownName(file.name)} · {sizeWords(file.size)}</span><CodeIcon name="x" />
    </button>
  {/each}
  {#if draft.warning}<p role="alert">{draft.warning}</p>{/if}
  </div>
  {/if}
</div>

<style>
  .inline, .files:not(.inline) .choices { display: contents; }
  .inline > button { grid-column: -4; grid-row: 1; }
  .inline .choices { grid-column: 1 / -1; max-block-size: 25dvh; overflow-y: auto; }
  .files:not(.inline), .inline .choices { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-1); min-inline-size: 0; }
  button { display: inline-flex; align-items: center; gap: var(--space-2); background: var(--surface-raised); color: var(--text); font: inherit; min-block-size: var(--target-min-touch); border-radius: var(--radius-pill); padding-inline: var(--space-3); border: var(--border-thin) solid var(--border-subtle); }
  button[aria-expanded] { min-inline-size: var(--target-min-touch); justify-content: center; padding-inline: var(--space-1); }
  .file, p { max-inline-size: 100%; overflow-wrap: anywhere; font-size: var(--text-sm); }
  .file span { min-inline-size: 0; }
  input[hidden] { display: none; }
</style>
