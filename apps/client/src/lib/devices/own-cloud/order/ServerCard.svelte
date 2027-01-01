<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { BASE } from '../suggested/first';
  import { markOf } from './system';

  interface Props {
    name: string;
    problem: string | undefined;
    /** The name of the system, for its mark. */
    mark: string;
    many: boolean;
    onname: (name: string) => void;
    amount: Snippet;
  }

  /** The server that comes: its mark and its name, which a person changes where it stands. */
  const { name, problem, mark, many, onname, amount }: Props = $props();
  const id = $props.id();
</script>

<div class="server">
  <span class="mark" class:many aria-hidden="true"><Icon name={markOf(mark)} size="lg" /></span>
  <div class="name" class:invalid={problem !== undefined}>
    <input
      aria-label="Name"
      aria-invalid={problem === undefined ? undefined : true}
      aria-describedby="{id}-hint"
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
      maxlength={63}
      value={name}
      oninput={(event) => { onname(event.currentTarget.value); }}
    />
    <span class="pencil"><Icon name="carbon:edit" size="sm" /></span>
  </div>
  {@render amount()}
  <p id="{id}-hint" role={problem === undefined ? undefined : 'alert'}>{problem ?? (many ? `${name.trim() || BASE}-1, ${name.trim() || BASE}-2 and so on` : '')}</p>
</div>

<style>
  .server {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    column-gap: var(--space-3);
  }

  .mark {
    display: grid;
    place-items: center;
    inline-size: var(--space-12);
    block-size: var(--space-12);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-panel);
    background: var(--surface-base);
  }

  /* More cards behind the first one. */
  .many {
    box-shadow: var(--space-1) calc(-1 * var(--space-1)) 0 calc(-1 * var(--border-thin)) var(--surface-overlay), calc(2 * var(--space-1)) calc(-2 * var(--space-1)) 0 calc(-1 * var(--border-thin)) var(--border-subtle);
  }

  .name {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-inline-size: 0;
    border-block-end: var(--border-thin) solid var(--border-strong);
  }

  .name:focus-within {
    border-color: var(--accent);
    box-shadow: 0 var(--border-thin) 0 0 var(--accent);
  }

  .invalid {
    border-color: var(--danger);
  }

  input {
    flex: 1;
    inline-size: 100%;
    min-inline-size: 0;
    min-block-size: var(--target-min-touch);
    padding: 0;
    border: 0;
    outline: none;
    background: none;
    color: var(--text);
    font: inherit;
    font-size: var(--text-xl);
    font-weight: var(--weight-medium);
  }

  .pencil {
    flex: none;
    color: var(--text-secondary);
  }

  p {
    grid-column: 2 / -1;
    margin: var(--space-1) 0 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  @container (max-width: 18rem) {
    .server {
      grid-template-columns: auto minmax(0, 1fr);
      row-gap: var(--space-2);
    }

    .server > :global(.stepper) {
      grid-column: 2;
      justify-self: start;
    }
  }

  p:empty {
    display: none;
  }

  [role='alert'] {
    color: var(--status-down);
  }
</style>
