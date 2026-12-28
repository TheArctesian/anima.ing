<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';

  interface Props {
    onclear: () => void;
    /** Select the next (or previous) match of `text` in the terminal; false when there is none. */
    onfind: (text: string, backwards: boolean, incremental: boolean) => boolean;
    /** Close the bar; the owner clears the match and returns the focus to the terminal. */
    onclose: () => void;
  }

  const { onfind, onclose, onclear }: Props = $props();
  let text = $state('');
  let missing = $state(false);

  function find(backwards: boolean, incremental = false) {
    if (!text) onclear();
    missing = text !== '' && !onfind(text, backwards, incremental);
  }

  function key(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      onclose();
    } else if (event.key === 'Enter' && event.currentTarget instanceof HTMLInputElement) {
      event.preventDefault();
      find(event.shiftKey);
    }
  }

  function focusInput(input: HTMLInputElement) {
    input.focus();
    input.select();
  }
</script>

<div class="find" role="search" aria-label="Find in terminal">
  <input
    type="text"
    aria-label="Find in terminal"
    placeholder="Find"
    autocomplete="off"
    spellcheck="false"
    enterkeyhint="search"
    bind:value={text}
    oninput={() => find(false, true)}
    onkeydown={key}
    {@attach focusInput}
  />
  <button type="button" onkeydown={key} aria-label="Previous match" title="Previous match (Shift+Enter)" onclick={() => find(true)} {@attach press()}>
    <span class="flip"><Icon name="carbon:chevron-down" size="sm" /></span>
  </button>
  <button type="button" onkeydown={key} aria-label="Next match" title="Next match (Enter)" onclick={() => find(false)} {@attach press()}>
    <Icon name="carbon:chevron-down" size="sm" />
  </button>
  <button type="button" onkeydown={key} aria-label="Close find" title="Close (Escape)" onclick={onclose} {@attach press()}>
    <Icon name="carbon:close" size="sm" />
  </button>
  <span class="status" role="status">{missing ? 'No match' : ''}</span>
</div>

<style>
  .find {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  input {
    flex: 1 1 calc(var(--space-16) * 2);
    box-sizing: border-box;
    min-inline-size: 0;
    max-inline-size: calc(var(--space-16) * 4);
    min-block-size: var(--target-min-desktop);
    padding: 0 var(--space-1);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
    font-family: var(--font-mono);
  }

  button {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    min-inline-size: var(--target-min-desktop);
    min-block-size: var(--target-min-desktop);
    padding: 0 var(--space-1);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    color: var(--text);
    font: inherit;
  }

  input:focus-visible,
  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: calc(var(--border-focus) * -1);
  }

  /* The chevron points down; the previous-match button turns it up. A fixed turn of a glyph, not motion. */
  .flip {
    display: flex;
    transform: rotate(180deg);
  }

  .status {
    flex: none;
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    white-space: nowrap;
  }
  @media (pointer: fine) {
    .find {
      --match-target: max(var(--target-min-desktop), var(--icon-md));
    }
  }

  button:hover {
    background: var(--surface-hover);
  }

  @media (pointer: coarse) {
    input, button {
      min-block-size: var(--target-min-touch);
    }

    button {
      min-inline-size: var(--target-min-touch);
    }
  }

  @container ssh-session (max-width: 17rem) {
    .find {
      display: grid;
      grid-template-columns: minmax(0, 1fr) repeat(2, var(--match-target, var(--target-min-touch)));
      gap: 0;
    }

    input {
      grid-column: 1 / 3;
      inline-size: 100%;
      max-inline-size: none;
    }

    button {
      min-block-size: var(--target-min-touch);
      padding: 0;
      border-color: transparent;
      background: transparent;
    }

    button:last-of-type {
      grid-area: 1 / 3;
    }

    .status {
      grid-area: 2 / 1;
      font-size: var(--text-xs);
    }
  }
</style>
