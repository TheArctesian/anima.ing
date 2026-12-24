<script lang="ts">
  import Menu from '../../../kit/Menu.svelte';
  import type { MenuEntry } from '../../../kit/menu';
  import TopBand from '../../../shell/TopBand.svelte';

  const { title, cloud = '', entries, onChoose }: { title: string; /** Who gets this conversation outside the machines of the person. */ cloud?: string; entries: readonly MenuEntry[]; onChoose: (id: string) => void } = $props();
</script>

<TopBand clearsWindowControls>
  <h1 title={title}>{title}</h1>
  {#if cloud !== ''}<span class="cloud">{cloud}</span>{/if}
  <Menu label="Chat options" face={{ icon: 'ellipsis' }} {entries} {onChoose} />
</TopBand>

<style>
  h1 {
    min-inline-size: 0;
    margin: 0 var(--space-1) 0 0;
    overflow: hidden;
    font-size: var(--code-text-body);
    font-weight: var(--weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .cloud {
    flex: none;
    color: var(--text-secondary);
    font-size: var(--code-text-meta);
    white-space: nowrap;
  }
</style>
