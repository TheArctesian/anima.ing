<script lang="ts">
  import { tick, type Snippet } from 'svelte';
  import type { FindState } from '../../details/FindBar.svelte';
  import '../git.css';
  import type { CommentAnchor, ReviewAction, ReviewComment } from '$lib/agent-threads/workspace/comments';
  import type { Checkpoint, Viewable } from '$lib/agent-threads/workspace/changes';
  import Counts from '../Counts.svelte';
  import GitIcon from '../GitIcon.svelte';
  import type { Changes, Scope } from '../git';
  import ChangesToolbar from './ChangesToolbar.svelte';
  import { findInPatches, revealPatchMatch, searchablePatches } from './find';
  import PatchView from './PatchView.svelte';
  import ReviewComments from './ReviewComments.svelte';

  /** Why the panel has no diff to show; the words are T3 Code's (`DiffPanel.tsx:1579-1677`). */
  export type PanelState = 'ready' | 'loading' | 'no-repository' | 'no-turns' | 'unsupported' | 'failed';

  interface Props {
    scope: Scope;
    /** The recent completed checkpoints of the chat. */
    turns: readonly number[];
    changes: Changes | undefined;
    checkpoint?: Checkpoint | undefined;
    worktree?: string | undefined;
    /** `ready` when there is a diff to show. */
    phase?: PanelState;
    /** The words of a load that failed. */
    failure?: string;
    singleFile?: boolean;
    viewed?: readonly Viewable[] | undefined;
    comments?: readonly ReviewComment[] | undefined;
    reviewing?: boolean;
    onReview?: ((action: ReviewAction) => Promise<boolean>) | undefined;
    saving?: string | undefined;
    markProblem?: string | undefined;
    onViewed?: ((file: Viewable, viewed: boolean) => void) | undefined;
    onHunk?: ((path: string, hunk: string, text: string) => void) | undefined;
    contextMessage?: string;
    actions?: Snippet;
    onScope: (scope: Scope) => void;
    onRefresh: () => void;
  }

  const { scope, turns, changes, checkpoint, worktree, phase = 'ready', failure, singleFile = false, viewed, comments = [], reviewing = false, onReview, saving, markProblem, onViewed, onHunk, contextMessage = '', actions, onScope, onRefresh }: Props = $props();
  const descriptionId = $props.id();
  const changedWords = 'This file changed since you marked it Viewed.';
  let edit = $state.raw<{ anchor: CommentAnchor; restore: () => void } | null>(null);
  let wrap = $state(false);
  let closed = $state<readonly string[]>([]);
  let expanded = $state<string | null>(null);

  let body = $state<HTMLDivElement>();
  let finding = $state(false);
  let query = $state('');
  let index = $state(0);
  let showingMatch = $state(false);
  const patches = $derived(searchablePatches(finding && phase === 'ready' ? changes?.files ?? [] : []));
  const results = $derived(findInPatches(patches, query));
  const selected = $derived(Math.max(0, Math.min(index, results.matches.length - 1)));
  const match = $derived(results.matches[selected]);
  const find = $derived<FindState>(query === '' ? { kind: 'idle' } : phase === 'loading' ? { kind: 'loading' } : {
    kind: 'matches', index: match === undefined ? 0 : selected + 1, total: results.matches.length, limited: results.limited,
  });

  $effect(() => {
    const target = showingMatch ? match : undefined;
    if (target !== undefined) void reveal(target, wrap);
  });

  // The same match can move across both axes when wrapping changes.
  async function reveal(target: typeof match, wrapped: boolean): Promise<void> {
    await tick();
    if (showingMatch && target === match && wrapped === wrap && body !== undefined) revealPatchMatch(body);
  }

  function closeFind(): void {
    finding = false;
    query = '';
    showingMatch = false;
  }

  function setQuery(value: string): void {
    query = value;
    index = 0;
    showingMatch = true;
  }

  function step(by: -1 | 1): void {
    const total = results.matches.length;
    if (total === 0) return;
    index = (selected + by + total) % total;
    showingMatch = true;
    // The current DOM is already available when there is only one occurrence.
    if (total === 1) void reveal(match, wrap);
  }

  const marks = $derived(new Map(viewed?.map((file) => [file.path, file])));
  const key = (choice: Scope): string => (choice.scope === 'turn' ? `turn-${String(choice.turn)}` : choice.scope);
  const empty = $derived(
    phase === 'no-repository'
      ? 'Changes are available for threads with an Anima worktree.'
      : phase === 'unsupported'
        ? 'Update the local Anima daemon to see changes.'
      : phase === 'no-turns'
        ? 'No completed turns yet.'
        : changes?.files.length === 0
          ? 'No net changes in this selection.'
          : undefined
  );

  const toggle = (path: string): void => {
    showingMatch = false;
    if (singleFile) {
      expanded = expanded === path ? null : path;
      return;
    }
    closed = closed.includes(path) ? closed.filter((other) => other !== path) : [...closed, path];
  };
</script>

<!--
  The diff surface of the right panel (T3 Code `DiffPanel.tsx:984-1822`, `DiffPanelShell.tsx:10-116`): a 40 px header
  with the scope and the tools, then one stacked diff for each file. Split view, the file tree and the list of commits
  are not in this stage.
-->
<section class="panel" aria-label="Changes">
  <ChangesToolbar {scope} {turns} {changes} {phase} {wrap} {finding} {query} {find}
    onScope={(chosen) => { index = 0; expanded = null; edit = null; onScope(chosen); }}
    onWrap={() => { wrap = !wrap; }}
    onRefresh={() => { expanded = null; edit = null; onRefresh(); }}
    onFind={() => { finding = true; }} onCloseFind={closeFind} onQuery={setQuery} onStep={step} />

  <div class="banners">
    {@render actions?.()}
    {#if checkpoint !== undefined}
      <p class="banner">
        Checkpoint <code title={checkpoint.commit}>{checkpoint.commit.slice(0, 12)}</code>
        {#if worktree !== undefined} · <code>{worktree}</code>{/if}
      </p>
    {/if}
    {#if contextMessage !== ''}<p class="banner" role="status">{contextMessage}</p>{/if}
    {#if markProblem !== undefined}
      <p class="banner" role="alert">{markProblem}</p>
    {:else if changes?.truncated === true}
      <p class="banner">This preview exceeds the size limit. Changes shown are incomplete. Totals include all changes.</p>
    {/if}
  </div>

  <div class="body" bind:this={body}>
    {#if phase === 'ready' && scope.scope !== 'uncommitted' && onReview !== undefined}
      {#key key(scope)}<ReviewComments {scope} {comments} anchor={edit?.anchor ?? null} busy={reviewing} onApply={onReview}
        onClose={(reason) => { if (reason === 'cancelled') edit?.restore(); edit = null; }} />{/key}
    {/if}
    {#if phase === 'loading' && changes === undefined}
      <p class="center" role="status">Loading changes...</p>
    {:else if phase === 'failed'}
      <p class="center failed" role="alert">{failure ?? 'The changes could not be loaded.'}</p>
    {:else if empty !== undefined}
      <p class="center">{empty}</p>
    {:else if changes !== undefined}
      {#each changes.files as file, index (file.path)}
        {@const current = showingMatch && match?.path === file.path ? match : undefined}
        {@const open = singleFile
          ? (showingMatch && match !== undefined ? match.path : expanded) === file.path
          : current !== undefined || !closed.includes(file.path)}
        {@const mark = marks.get(file.path)}
        {@const description = `${descriptionId}-${String(index)}`}
        <article>
          {#snippet fileHeading()}
            <div class="file-band"><h3>
              <button type="button" class="file" aria-expanded={open} onclick={() => { toggle(file.path); }}>
                <span class="turn" class:open><GitIcon name="chevron-right" /></span>
                <span class="path" title={file.path}>{file.old_path === undefined ? file.path : `${file.old_path} → ${file.path}`}</span>
                <span class="kind">{file.kind}</span>
                <Counts additions={file.additions} deletions={file.deletions} />
              </button>
            </h3>
            {#if mark !== undefined && onViewed !== undefined}
              <label class="viewed">
                <input type="checkbox" checked={mark.state === 'viewed'} disabled={reviewing || saving !== undefined}
                  aria-label={`Viewed ${file.path}`} aria-describedby={mark.state === 'changed' ? description : undefined}
                  onchange={(event) => {
                    const next = event.currentTarget.checked;
                    event.currentTarget.checked = mark.state === 'viewed';
                    onViewed(mark, next);
                  }} />
                Viewed
              </label>
              {#if mark.state === 'changed'}
                <span class="changed" title={changedWords}>Changed</span>
                <span class="said" id={description}>{changedWords}</span>
              {/if}
            {/if}
            </div>
          {/snippet}
          {#if !open || file.binary === true}{@render fileHeading()}{/if}
          {#if open}
            {#if file.binary === true}
              <p class="center">Binary file</p>
            {:else}
              {@const patch = file.patch}
              <PatchView {fileHeading} {body} path={file.path} {patch} {wrap} match={current}
                onHunk={onHunk === undefined ? undefined : (hunk, text) => onHunk(file.path, hunk, text)}
                onComment={mark !== undefined && patch !== undefined && onReview !== undefined ? (side, line, trigger) => {
                  const fileButton = trigger.closest('article')?.querySelector<HTMLButtonElement>('button.file');
                  const anchor = { id: crypto.randomUUID(), path: file.path, proof: mark.proof, patch, side, line };
                  edit = { anchor, restore: () => (trigger.isConnected ? trigger : fileButton)?.focus() };
                } : undefined}
              />
            {/if}
          {/if}
        </article>
      {/each}
    {/if}
  </div>
</section>

<style>
  .panel {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    min-inline-size: 0;
    block-size: 100%;
    background: var(--surface-base);
    color: var(--text);
    font-size: var(--git-small);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .banner {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    background: var(--surface-sunken);
    color: var(--git-quiet);
    font-size: var(--git-meta);
    overflow-wrap: anywhere;
  }

  .body {
    grid-row: 3;
    min-block-size: 0;
    overflow-y: auto;
    scrollbar-width: thin;
  }

  .center {
    margin: 0;
    padding: var(--space-8) var(--space-4);
    color: var(--git-quiet);
    font-size: var(--git-meta);
    text-align: center;
  }

  .failed {
    color: var(--status-down-text);
  }

  article {
    border-block-end: var(--border-thin) solid var(--git-line);
  }

  .file-band {
    /* The panel resize handle and WebKit overlay scrollbar intercept edge clicks. */
    padding-inline: var(--space-2) var(--space-4);
    display: flex;
    align-items: center;
    margin: 0;
    background: var(--surface-base);
  }

  h3 {
    min-inline-size: 0;
    flex: 1;
    margin: 0;
    font: inherit;
  }

  .viewed, .changed {
    flex: none;
    margin-inline-end: var(--space-2);
    font-size: var(--git-meta);
    white-space: nowrap;
  }

  .viewed {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }

  .changed { color: var(--git-quiet); }

  .file {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    inline-size: 100%;
    min-block-size: var(--git-row);
    padding-inline: var(--space-1);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
  }

  .file:hover {
    background: var(--surface-hover);
  }

  .turn {
    display: inline-flex;
    color: var(--git-quiet);
  }

  .turn.open {
    rotate: 90deg;
  }

  .path {
    flex: 1;
    min-inline-size: 0;
    overflow: hidden;
    font-family: var(--font-mono);
    font-size: var(--git-meta);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .kind {
    color: var(--git-quiet);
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
