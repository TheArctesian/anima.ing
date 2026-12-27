<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';

  const { repositories, onchoose }: {
    repositories: readonly string[];
    onchoose: (name: string, control: HTMLButtonElement) => void;
  } = $props();
</script>

{#if repositories.length > 0}
  <details>
    <summary>Featured by Anima <span>{repositories.length}</span></summary>
    <ul>
      {#each repositories as name (name)}
        <li>
          <button type="button" aria-label="Find {name}" onclick={(event) => onchoose(name, event.currentTarget)}>
            <span>{name}</span>
            <Icon name="carbon:search" size="sm" />
          </button>
        </li>
      {/each}
    </ul>
  </details>
{/if}

<style>
  details {
    padding: var(--space-2) var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
  }

  summary {
    padding-block: var(--space-1);
    cursor: pointer;
  }

  summary span {
    margin-inline-start: var(--space-1);
    color: var(--text-secondary);
  }

  ul {
    display: grid;
    gap: var(--space-1);
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
  }

  button {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--space-2);
    align-items: center;
    inline-size: 100%;
    padding: var(--space-2);
    border: 0;
    border-radius: var(--radius-sm);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  button:hover {
    background: var(--surface-hover);
  }

  button span {
    overflow-wrap: anywhere;
    font-family: var(--font-mono);
  }
  @media (max-width: 767.98px) {
    summary, button { min-block-size: var(--target-min-touch); }
  }
</style>
