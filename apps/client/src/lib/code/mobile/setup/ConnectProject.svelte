<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  const { computers, refresh }: { computers: () => void; refresh: () => void } = $props();
</script>

<div class="connect">
  <span class="symbol"><CodeIcon name="laptop" size="lg" /></span>
  <h2>Where should we work?</h2>
  <p>Choose a computer, a managed workspace or the hub. Your draft stays here while you choose.</p>
  <div class="actions">
    <button type="button" onclick={computers}>Choose workspace</button>
    <button type="button" class="refresh" onclick={refresh}><CodeIcon name="refresh-cw" />Refresh projects</button>
  </div>
</div>

<style>
  .connect {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    flex: 1;
    gap: var(--space-3);
    text-align: center;
    padding-block: var(--space-6);
  }
  .symbol {
    display: grid;
    place-items: center;
    inline-size: var(--space-16);
    block-size: var(--space-16);
    background: var(--accent-tint);
    color: var(--accent);
    border-radius: var(--space-5);
    margin-block-end: var(--space-2);
  }
  .symbol :global(.code-icon) { inline-size: var(--space-8); block-size: var(--space-8); }
  h2 { margin: 0; font-size: var(--text-2xl); font-weight: var(--weight-medium); letter-spacing: var(--tracking-tight); }
  p { margin: 0; max-inline-size: 32ch; font-size: var(--text-lg); line-height: var(--leading-normal); color: var(--text-secondary); }
  .actions { display: grid; gap: var(--space-1); margin-block-start: var(--space-3); }
  button {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    min-block-size: var(--target-min-touch);
    padding-inline: var(--space-5);
    border-radius: var(--radius-pill);
    border: 0;
    background: var(--text);
    color: var(--surface-sunken);
    font: inherit;
    font-weight: var(--weight-medium);
  }
  .refresh { background: transparent; color: var(--text-secondary); font-size: var(--text-md); }
</style>
