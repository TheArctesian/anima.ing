<script lang="ts">
  let { mac }: { mac: boolean } = $props();
</script>

<span>{mac ? 'This Mac' : 'This computer'}</span>

<style>
  span {
    flex: none;
    padding-inline: var(--space-1);
    border-radius: var(--radius-sm);
    background: var(--accent-tint);
    color: var(--accent);
    font-family: var(--font-ui);
    font-size: var(--text-xs);
    line-height: var(--leading-normal);
    white-space: nowrap;
  }
</style>
