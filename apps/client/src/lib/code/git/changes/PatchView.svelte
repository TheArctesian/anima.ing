<script lang="ts">
  import '../git.css';
  import { on } from 'svelte/events';
  import '$lib/code/syntax/palette.css';
  import type { Snippet } from 'svelte';
  import type { Side } from '$lib/agent-threads/workspace/comments';
  import type { PatchMatch } from './find';
  import { readPatch } from './patch';
  import { hunkContexts } from './hunk-context';
  import { patchColours, sliceInk, type Colours, type Ink } from './syntax/colours';

  interface Props {
    /** Keep the same heading mounted when collapsing the file so keyboard focus survives. */
    open?: boolean;
    fileHeading?: Snippet;
    body?: HTMLElement | undefined;
    /** The path of the file, for the name of the region. */
    path: string;
    /** The patch of this one file; absent when the runner left it out. */
    patch: string | undefined;
    /** Long lines wrap, or the view scrolls sideways. */
    wrap?: boolean;
    match?: PatchMatch | undefined;
    onHunk?: ((hunk: string, text: string) => void) | undefined;
    onComment?: ((side: Side, line: number, trigger: HTMLButtonElement) => void) | undefined;
  }

  const { open = true, fileHeading, body, path, patch, wrap = false, match, onComment, onHunk }: Props = $props();
  const view = $derived(patch === undefined ? undefined : readPatch(patch));
  const hunks = $derived(patch !== undefined && view !== undefined && onHunk !== undefined ? hunkContexts(patch, view) : undefined);
  const hunkCount = $derived(view?.lines.filter((line) => line.kind === 'hunk').length ?? 0);
  let tools = $state<HTMLDivElement>();
  let region = $state<HTMLDivElement>();
  let colours = $state.raw<Colours>();
  let selected = $state<{ path: string; patch: string | undefined; index: number }>();
  const current = $derived(selected?.path === path && selected.patch === patch ? selected.index : 0);

  // Collapsing removes the rows but keeps the file button mounted for keyboard focus.
  $effect(() => {
    if (!open) selected = undefined;
  });

  $effect(() => {
    colours = undefined;
    if (!open || !view) return;
    let stale = false;
    void patchColours(path, view.lines, () => stale).then(result => {
      if (stale || !result || !region) return;
      // Replacing literal text with spans would discard a selection made while loading.
      const selection = document.getSelection();
      if (selection && !selection.isCollapsed && selection.rangeCount > 0 && selection.getRangeAt(0).intersectsNode(region)) return;
      colours = result;
    });
    return () => { stale = true; };
  });

  // WebKit can leave the focused patch stationary on arrow keys.
  function panPatch(node: HTMLDivElement) {
    return on(node, 'keydown', event => {
      if (event.target !== node || event.defaultPrevented || event.isComposing) return;
      if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
      if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
      if (node.scrollWidth <= node.clientWidth) return;
      event.preventDefault();
      node.scrollBy({ left: event.key === 'ArrowLeft' ? -40 : 40, behavior: 'instant' });
    });
  }

  function stepHunk(direction: -1 | 1): void {
    const next = current + direction;
    if (next < 0 || next >= hunkCount) return;
    if (!region) return;
    const hunk = region.querySelectorAll<HTMLTableRowElement>('tr.hunk')[next];
    if (hunk === undefined) return;
    selected = { path, patch, index: next };
    // Find may have panned to a distant column. Reveal the header and change signs again.
    region.scrollLeft = 0;
    if (!body?.clientHeight) {
      hunk.scrollIntoView({ block: 'center', inline: 'nearest' });
      return;
    }
    // Keep the workspace still. Centre the hunk in the space below the pinned file and controls.
    const pinned = tools?.getBoundingClientRect().height ?? 0;
    const row = hunk.getBoundingClientRect();
    body.scrollTop += row.top - body.getBoundingClientRect().top - Math.max(pinned, (body.clientHeight + pinned - row.height) / 2);
  }
</script>

{#snippet coloured(tokens: readonly Ink[])}
  {#each tokens as token, i (i)}<span style:color={token.color}>{token.content}</span>{/each}
{/snippet}

{#snippet textOf(text: string, row: number)}
  {@const tokens = colours?.get(row)}
  {#if match?.row === row}
    {@const source = tokens ?? [{ content: text }]}
    {@const before = sliceInk(source, 0, match.start)}
    {@const after = sliceInk(source, match.end, text.length)}
    {@render coloured(before)}<mark data-patch-match>{text.slice(match.start, match.end)}</mark>{@render coloured(after)}
  {:else if tokens}
    {@render coloured(tokens)}
  {:else}
    {text}
  {/if}
{/snippet}

{#snippet coordinate(side: Side, number: number | undefined)}
  {#if number !== undefined && onComment !== undefined}
    <button type="button" class="coordinate" aria-label={`Comment on ${side} line ${String(number)} of ${path}`} onclick={(event) => onComment(side, number, event.currentTarget)}>{number}</button>
  {:else}
    {number ?? ''}
  {/if}
{/snippet}

<!--
  The stacked diff of one file (T3 Code `DiffPanel.tsx:1579-1822`, `diffs/DiffFileStatus.tsx`): old and new line numbers,
  a sign for each changed line so that colour is never the only mark, and the tint of the status colours.
-->
{#if fileHeading || hunkCount > 1}
  <div class="patch-tools" bind:this={tools}>
    {@render fileHeading?.()}
    {#if hunkCount > 1}
      <div class="hunk-navigation" role="group" aria-label={`Hunk navigation for ${path}`}>
        <button type="button" aria-disabled={current === 0} onclick={() => stepHunk(-1)}>Previous hunk</button>
        <button type="button" aria-disabled={current === hunkCount - 1} onclick={() => stepHunk(1)}>Next hunk</button>
        <span role="status">Hunk {current + 1} of {hunkCount}</span>
      </div>
    {/if}
  </div>
{/if}
{#if open && view === undefined}
  <p class="note">No patch available for this selection.</p>
{:else if view !== undefined}
  <!-- The view scrolls, so the keyboard must reach it. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="patch syntax" class:wrap role="region" aria-label="Diff of {path}" tabindex="0" {@attach panPatch} bind:this={region}>
    <table>
      <tbody>
        {#each view.lines as line, index (index)}
          {#if line.kind === 'hunk' || line.kind === 'note'}
            {@const excerpt = hunks?.get(index)}
            <tr class={line.kind}><td colspan="4">
              {@render textOf(line.text, index)}
              {#if excerpt !== undefined}<button class="add-hunk" type="button" onclick={() => onHunk?.(line.text, excerpt)}>Add hunk to draft</button>{/if}
            </td></tr>
          {:else}
            <tr class={line.kind}>
              <td class="number">{@render coordinate('old', line.old)}</td>
              <td class="number">{@render coordinate('new', line.new)}</td>
              <td class="sign">{line.kind === 'added' ? '+' : line.kind === 'removed' ? '-' : ''}<span class="said">{line.kind === 'added' ? 'added' : line.kind === 'removed' ? 'removed' : ''}</span></td>
              <td class="text">{@render textOf(line.text, index)}</td>
            </tr>
          {/if}
        {/each}
      </tbody>
    </table>
  </div>
  {#if view.more > 0}
    <p class="note">This file is too large to show in full. Counts include all changes. {view.more} more lines.</p>
  {/if}
{/if}

<style>
  .patch-tools {
    position: sticky;
    inset-block-start: 0;
    z-index: var(--layer-sticky);
  }

  .hunk-navigation {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-3);
    background: var(--surface-base);
    font-size: var(--git-meta);
  }

  .hunk-navigation button {
    min-block-size: var(--control-sm);
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: inherit;
    font: inherit;
  }

  .hunk-navigation button[aria-disabled='true'] { opacity: var(--opacity-disabled); }
  .hunk-navigation button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  .hunk-navigation span { color: var(--git-quiet); }

  .patch {
    overflow-x: auto;
    font-family: var(--font-mono);
    font-size: var(--git-meta);
    line-height: var(--leading-normal);
    scrollbar-width: thin;
  }

  /* Keep the last selected line above the horizontal overlay scrollbar after a search jump. */
  .patch:not(.wrap):has(mark[data-patch-match]) {
    padding-block-end: var(--space-4);
  }

  .patch:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  table {
    min-inline-size: 100%;
    border-collapse: collapse;
  }

  td {
    padding: 0 var(--space-2);
    white-space: pre;
    vertical-align: top;
  }

  .wrap td.text {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .number {
    inline-size: 1%;
    color: var(--git-quiet);
    font-variant-numeric: tabular-nums;
    text-align: end;
    user-select: none;
  }

  .number:has(.coordinate) { padding-inline: 0; }

  .coordinate {
    inline-size: 100%;
    padding: 0 var(--space-2);
    text-align: inherit;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
  }

  .add-hunk {
    display: block;
    min-block-size: var(--control-sm);
    margin-block-start: var(--space-1);
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
  }

  .coordinate:hover { text-decoration: underline; }

  .coordinate:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .sign {
    inline-size: 1%;
    padding-inline: 0;
    user-select: none;
  }

  .text {
    user-select: text;
  }

  /* Keep the change tint in the gutter. The shared syntax palette needs a
     neutral surface, especially for comments and keywords on Nord. */
  .added .number, .removed .number {
    color: var(--text);
  }

  .text, .sign {
    background: var(--surface-base);
  }

  mark {
    color: var(--surface-base);
    background: var(--status-warning-text);
  }

  .added {
    background: var(--git-added-tint);
  }

  .added .sign {
    color: var(--git-added);
  }

  .removed {
    background: var(--git-removed-tint);
  }

  .removed .sign {
    color: var(--git-removed);
  }

  .hunk td,
  .note td,
  .note {
    color: var(--git-quiet);
  }

  .hunk td {
    padding-block: var(--space-1);
    background: var(--surface-sunken);
  }

  p.note {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    font-size: var(--git-meta);
  }

  .said {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
