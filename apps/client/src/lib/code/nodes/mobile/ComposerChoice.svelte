<script lang="ts" generics="T extends string">
  import CodeIcon from '../../icons/CodeIcon.svelte';

  let { label, choices, value = $bindable(), disabled, phone }: {
    label: string;
    choices: Record<T, string>;
    value: T;
    disabled: boolean;
    phone: boolean;
  } = $props();
</script>

{#snippet picker()}
  <select aria-label={label} bind:value {disabled}>
    {#each Object.keys(choices) as key (key)}
      <option value={key}>{choices[key as T]}</option>
    {/each}
  </select>
{/snippet}

{#if phone}
  <!-- Let long permission names wrap while the native picker owns touch, focus and speech. -->
  <span class="choice" class:disabled>
    <span aria-hidden="true">{choices[value]}</span>
    <CodeIcon name="chevron-down" />
    {@render picker()}
  </span>
{:else}
  {@render picker()}
{/if}

<style>
  .choice {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    min-inline-size: var(--target-min-touch);
    min-block-size: var(--target-min-touch);
    padding: var(--space-1) var(--space-2);
    box-sizing: border-box;
    border-radius: var(--radius-pill);
    background: var(--surface-hover);
    color: var(--text);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
    --icon-sm: min(1rem, 20px);
    text-align: center;
  }
  .choice :global(.code-icon) { color: var(--text-secondary); }
  @container node-prompt (inline-size < max(310px, 19rem)) {
    .choice { padding-inline: var(--space-1); border-radius: var(--space-3); }
  }
  .choice.disabled { opacity: var(--opacity-disabled); }
  .choice:focus-within { outline: var(--border-focus) solid var(--focus-ring); outline-offset: var(--border-thin); }
  :global(.node-code.phone) .choice select { padding: 0; border: 0; }
  .choice select { position: absolute; inset: 0; inline-size: 100%; block-size: 100%; opacity: 0; }
</style>
