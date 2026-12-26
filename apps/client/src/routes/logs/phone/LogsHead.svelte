<script lang="ts">
  import { tick } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import '$lib/nav/phone/head.css';

  interface Props {
    /** The search text of the log filter. */
    text: string;
    onTextChange: (text: string) => void;
  }

  const { text, onTextChange }: Props = $props();
  let open = $state(false);
  let button: HTMLButtonElement | undefined = $state();
  let field: HTMLInputElement | undefined = $state();
  $effect(() => {
    if (text !== '') open = true;
  });

  /** The button opens the field and puts the focus in it; a second press closes it and clears the search. */
  async function toggle(): Promise<void> {
    open = !open;
    if (open) {
      await tick();
      field?.focus();
      return;
    }
    onTextChange('');
    button?.focus();
  }
</script>

<!-- The search of the Logs page in the phone layout (mockup 6): a button that opens a search field (LOG-011). -->
<div class="pagehead">
  <!-- tabindex="0": WebKit skips plain buttons when Tab is pressed unless they are focusable (NAV-005). -->
  <button bind:this={button} type="button" class="phone-head-button" tabindex="0" aria-label="Search logs" aria-expanded={open} onclick={() => void toggle()} {@attach press()}><Icon name={open ? 'carbon:close' : 'carbon:search'} size="lg" /></button>
</div>
{#if open}
  <label class="phone-search" role="search">
    <span class="label">Search logs</span>
    <Icon name="carbon:search" size="lg" />
    <input
      bind:this={field}
      type="search"
      placeholder="Search"
      maxlength="200"
      value={text}
      oninput={(event) => onTextChange(event.currentTarget.value)}
      onkeydown={(event) => {
        if (event.key !== 'Escape' || event.isComposing) return;
        event.preventDefault();
        event.stopPropagation();
        void toggle();
      }}
    />
  </label>
{/if}
