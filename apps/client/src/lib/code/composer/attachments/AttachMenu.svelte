<script lang="ts">
  import { tick } from 'svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { press } from '$lib/motion/roles/press';
  import Tooltip from '../../kit/Tooltip.svelte';
  import type { Can } from '../draft';
  import type { AttachmentSource } from './attach';
  import ComposerTools from '../mentions/tools/ComposerTools.svelte';
  import type { ToolEntry } from '../mentions/tools/menu';
  import type { ContextSource, ContextSources } from '../context/sources';
  import PromptStash from '../stash/PromptStash.svelte';
  import { promptStash } from '../stash/store';

  interface Props {
    can: Can;
    onFiles: (files: readonly File[], source: AttachmentSource) => void;
    tools: readonly ToolEntry[];
    onTool: (entry: ToolEntry) => void;
    sources?: ContextSources | undefined;
    workspace?: (() => void) | undefined;
    draft?: string;
    onInsertSaved?: (text: string) => boolean;
  }

  const { can, onFiles, tools, onTool, workspace, sources, draft, onInsertSaved }: Props = $props();
  const stash = promptStash();
  const saved = $derived(stash !== undefined && onInsertSaved !== undefined);
  const offered = $derived(can.can || tools.length > 0 || workspace !== undefined || saved || (sources?.offered.length ?? 0) > 0);
  const label = $derived(!offered && !can.can ? `Add to message. ${can.reason}` : 'Add to message');
  const presentations = {
    files: { label: 'File lines', icon: 'file-text' },
    changes: { label: 'Diff hunk', icon: 'file-diff' },
    terminal: { label: 'Terminal excerpt', icon: 'terminal' },
  } as const;
  const id = $props.id();
  let host = $state<HTMLDivElement>();
  let panel = $state<HTMLDivElement>();
  let files = $state<HTMLInputElement>();
  let photos = $state<HTMLInputElement>();
  let open = $state(false);

  function close(returnFocus: boolean): void {
    open = false;
    if (returnFocus) host?.querySelector('button')?.focus();
  }

  async function toggle(): Promise<void> {
    if (!offered) return;
    if (open) { close(true); return; }
    open = true;
    await tick();
    panel?.querySelector<HTMLElement>('button:not(:disabled), summary')?.focus();
  }

  function choose(input: HTMLInputElement | undefined): void {
    close(true);
    if (can.can) input?.click();
  }

  function tool(entry: ToolEntry): void {
    close(true);
    onTool(entry);
  }

  function reference(): void {
    close(true);
    workspace?.();
  }

  function openSource(source: ContextSource): void {
    close(false);
    sources?.open(source);
  }

  function chosen(event: Event & { currentTarget: HTMLInputElement }, source: AttachmentSource): void {
    const selected = [...(event.currentTarget.files ?? [])];
    event.currentTarget.value = '';
    if (selected.length > 0 && can.can) onFiles(selected, source);
  }

  function outside(event: PointerEvent): void {
    if (open && host !== undefined && !event.composedPath().includes(host)) close(false);
  }

  function key(event: KeyboardEvent): void {
    if (!open) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      const children = [...(panel?.querySelectorAll<HTMLElement>('button:not(:disabled), summary') ?? [])];
      const at = children.findIndex((button) => button === document.activeElement);
      children[(at + (event.key === 'ArrowDown' ? 1 : -1) + children.length) % children.length]?.focus();
    }
  }
</script>

<svelte:window onpointerdown={outside} />
<div class="attach-menu" bind:this={host} onfocusout={(event) => { if (!host?.contains(event.relatedTarget as Node | null)) close(false); }}>
  <input type="file" multiple hidden tabindex="-1" bind:this={files} onchange={(event) => chosen(event, 'file-picker')} />
  <input type="file" accept="image/*" multiple hidden tabindex="-1" bind:this={photos} onchange={(event) => chosen(event, 'photo-picker')} />
  <Tooltip text={label} side="below">
    <button class="trigger" type="button" tabindex="0" aria-label={label}
      aria-expanded={open && offered} aria-controls={open && offered ? id : undefined} aria-disabled={!offered}
      onclick={() => void toggle()} {@attach press()}><CodeIcon name="plus" /></button>
  </Tooltip>
  {#if open && offered}
    <div class="choices" role="dialog" tabindex="-1" aria-label="Add to message" id={id} bind:this={panel} onkeydown={key}>
      <button type="button" disabled={!can.can} onclick={() => choose(files)}><CodeIcon name="paperclip" />Files</button>
      <button type="button" disabled={!can.can} onclick={() => choose(photos)}><CodeIcon name="image" />Photos</button>
      {#if !can.can}<p class="reason">{can.reason}</p>{/if}
      {#if workspace !== undefined}
        <button type="button" onclick={reference}><CodeIcon name="folder-plus" />File or folder reference</button>
      {/if}
      {#each sources?.offered ?? [] as source (source)}
        <button type="button" onclick={() => openSource(source)}>
          <CodeIcon name={presentations[source].icon} />{presentations[source].label}
        </button>
      {/each}
      <ComposerTools entries={tools} choose={tool} />
      {#if stash !== undefined && onInsertSaved !== undefined}<PromptStash scope={stash} draft={draft ?? ''} onInsert={onInsertSaved} />{/if}
    </div>
  {/if}
</div>

<style>
  .attach-menu { position: relative; flex: none; }
  .trigger {
    display: grid;
    place-items: center;
    inline-size: var(--code-composer-icon-button);
    block-size: var(--code-composer-icon-button);
    padding: 0;
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--code-quiet-text);
  }

  .trigger[aria-disabled='true'] { opacity: var(--opacity-disabled); }
  .trigger:hover:not([aria-disabled='true']), .trigger[aria-expanded='true'] { background: var(--surface-hover); color: var(--text); }
  .trigger:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }

  .choices {
    position: absolute;
    inset-inline-start: 0;
    inset-block-end: calc(100% + var(--space-1));
    z-index: var(--layer-popover);
    display: grid;
    inline-size: max-content;
    min-inline-size: 10rem;
    max-inline-size: min(24rem, 80vw);
    max-block-size: min(24rem, 60dvh);
    overflow: auto;
    padding: var(--space-1);
    border: var(--border-thin) solid var(--code-composer-line);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    box-shadow: var(--elevation-2);
  }

  .choices button {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    min-block-size: var(--control-sm);
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
  }

  .reason { margin: 0; padding: var(--space-1) var(--space-2); color: var(--text-secondary); font-size: var(--text-xs); }
  .choices button:disabled { opacity: var(--opacity-disabled); }
  .choices button:hover:not(:disabled) { background: var(--surface-hover); }
  .choices button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
</style>
