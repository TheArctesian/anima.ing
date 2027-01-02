<!-- The two ways to get a device: add a computer, or make a server in the person's own cloud (CVM-035). -->
<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';

  interface Props {
    onAddDevice: () => void;
    onNewServer: (() => void) | undefined;
    /** In the head of the list, "Add device" is the main button and stays at the end. */
    head?: boolean;
  }

  const { onAddDevice, onNewServer, head = false }: Props = $props();
</script>

{#snippet newServer()}
  {#if onNewServer !== undefined}<FormButton icon="carbon:add" onclick={onNewServer}>New server</FormButton>{/if}
{/snippet}

<div class="add" class:head>
  {#if head}{@render newServer()}{/if}
  <FormButton tone={head ? 'primary' : 'secondary'} icon="carbon:add" onclick={onAddDevice}>Add device</FormButton>
  {#if !head}{@render newServer()}{/if}
</div>

<style>
  .add {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--space-2);
  }

  /* In a narrow panel beside the map, the title and its two buttons keep one line. */
  @container atlas-workspace (max-inline-size: 56rem) {
    .head :global(button) { gap: var(--space-1); padding-inline: var(--space-2); }
  }

  @container atlas-workspace (max-inline-size: 48rem) {
    .head:has(:global(button + button)) :global(.icon) { display: none; }
  }
</style>
