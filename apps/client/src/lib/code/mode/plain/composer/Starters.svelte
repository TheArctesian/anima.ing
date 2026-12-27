<script lang="ts">
  import CodeIcon from '../../../icons/CodeIcon.svelte';

  const { onpick }: { onpick: (prompt: string) => void } = $props();
  const starters = [
    { icon: 'pencil', label: 'Write', prompt: 'Help me write ' },
    { icon: 'list-checks', label: 'Plan', prompt: 'Make a step-by-step plan for ' },
    { icon: 'sparkles', label: 'Explore', prompt: 'Give me a few ideas for ' },
  ] as const;
</script>

<div role="group" aria-label="Start a draft">
  {#each starters as item (item.label)}
    <button type="button" onclick={() => onpick(item.prompt)}>
      <CodeIcon name={item.icon} />{item.label}
    </button>
  {/each}
</div>

<style>
  div {
    display: none;
    justify-content: center;
    gap: var(--space-2);
  }

  @container suggestions (width >= 20rem) and (height >= 4rem) {
    div { display: flex; }
  }

  @container conversation (height < 32rem) {
    div { display: none; }
  }

  @container suggestions (width < 23rem) {
    div { --starter-pad: var(--space-2); }
  }

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    padding-inline: var(--starter-pad, var(--space-3));
    min-block-size: var(--target-min-touch);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-pill);
    color: var(--text-secondary);
    background: transparent;
    font: inherit;
    font-size: var(--text-sm);
    cursor: pointer;
  }

  button :global(svg) { color: var(--accent); }

  button:is(:hover, :focus-visible) {
    background: var(--accent-tint);
    color: var(--text);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
