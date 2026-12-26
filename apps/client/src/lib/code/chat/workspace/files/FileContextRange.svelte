<script lang="ts">
  import { boundedExcerpt, type AddDraftContext } from '../../../composer/context/context';
  import { sourceLines } from '../../../panel/files/viewers/lines';

  interface Props {
    text: string;
    path: string;
    thread: string;
    worktree: string;
    onContext: AddDraftContext;
  }

  const { text, path, thread, worktree, onContext }: Props = $props();
  const rows = $derived(sourceLines(text).length);
  const breaks = $derived([...text.matchAll(/\r\n|\n|\r/g)]);
  let first = $state<number | undefined>(1);
  let last = $state<number | undefined>(1);
  let notice = $state('');

  function add(event: SubmitEvent): void {
    event.preventDefault();
    const start = first;
    const end = last;
    if (start === undefined || end === undefined || !Number.isSafeInteger(start) || !Number.isSafeInteger(end) || start < 1 || end > rows || start > end) {
      notice = 'Enter a valid range of lines.';
      return;
    }
    const previous = breaks[start - 2];
    const excerpt = text.slice(previous === undefined ? 0 : previous.index + previous[0].length, breaks[end - 1]?.index);
    notice = !boundedExcerpt(excerpt) ? 'Choose a shorter range with text.' :
      onContext(thread, { kind: 'file-lines', sourceThread: thread, worktree, path, first: start, last: end, text: excerpt })
        ? 'File lines added to draft.' : 'Could not add these lines to this draft.';
  }
</script>

<details data-file-range>
  <summary>Add file lines to draft</summary>
  <form onsubmit={add} oninput={() => { notice = ''; }}>
    <label>First line <input type="number" min="1" max={rows} required bind:value={first} /></label>
    <label>Last line <input type="number" min="1" max={rows} required bind:value={last} /></label>
    <button type="submit">Add lines</button>
  </form>
  {#if notice !== ''}<p role="status">{notice}</p>{/if}
</details>

<style>
  details {
    margin: var(--space-1) var(--space-3);
    font-size: var(--code-text-meta);
  }

  summary { cursor: pointer; }

  form {
    display: flex;
    align-items: end;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding-block: var(--space-2);
  }

  label { display: grid; gap: var(--space-1); }

  input,
  button {
    min-block-size: var(--control-sm);
    max-inline-size: 8rem;
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
  }

  p { margin: 0; }

  @media (any-pointer: coarse), (width < 40rem) {
    details { margin-block: 0; }
    summary { line-height: var(--target-min-touch); }
    form { padding-block-start: 0; }

    input,
    button {
      min-inline-size: var(--target-min-touch);
      min-block-size: var(--target-min-touch);
    }
  }
</style>
