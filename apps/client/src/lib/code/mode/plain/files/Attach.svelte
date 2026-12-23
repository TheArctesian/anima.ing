<script lang="ts">
  import IconButton from '../../../kit/IconButton.svelte';
  import Tooltip from '../../../kit/Tooltip.svelte';
  import type { Attachments } from './attachments.svelte';

  const { files, disabled }: { files: Attachments; disabled: boolean } = $props();
  let picker: HTMLInputElement;

  function choose(): void {
    void files.attach(Array.from(picker.files ?? []));
    picker.value = '';
  }
</script>

<input type="file" hidden multiple bind:this={picker} onchange={choose} disabled={disabled || files.reading} />
<Tooltip text="Attach files">
  <IconButton label="Attach files" icon="plus" disabled={disabled || files.reading} onclick={() => picker.click()} />
</Tooltip>
