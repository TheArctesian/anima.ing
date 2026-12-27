<script lang="ts">
  import { tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import TextField from './TextField.svelte';

  interface Props {
    host: string;
    /** The web client: the hub is the one that served the page, so it is told but cannot be changed (CLI-002). */
    fixed?: boolean;
    phone: boolean;
    editing: boolean;
    text: string;
    problem: string | undefined;
    /** Enter or Save commits the address. */
    onsave: () => void;
    /** Escape or Cancel restores the current address. */
    oncancel: () => void;
  }

  let { host, fixed = false, phone, editing = $bindable(), text = $bindable(), problem = $bindable(), onsave, oncancel }: Props = $props();
  let field: HTMLInputElement | undefined = $state();

  // The field exists only while editing, so focus moves into it the moment it appears.
  $effect(() => {
    field?.focus();
    if (!phone || !field) return;
    revealEditor();
    window.addEventListener('resize', revealEditor);
    return () => window.removeEventListener('resize', revealEditor);
  });

  // Keep the actions with the focused input when a software keyboard shrinks the layout.
  // If the whole form cannot fit, leave the browser's scroll to the caret alone.
  function revealEditor(): void {
    const form = field?.form;
    if (form && field === document.activeElement && form.offsetHeight <= window.innerHeight) {
      form.scrollIntoView({ block: 'nearest' });
    }
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    onsave();
    // After a tap, return to the field once its validation message is attached.
    await tick();
    if (phone && problem !== undefined) {
      field?.focus();
      revealEditor();
    }
  }

  function keyed(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    oncancel();
  }
</script>

<!-- Only the desktop app can change its hub; a browser talks only to the hub that served the page (CLI-002, NAV-009). -->
{#if fixed}
  <p class="line"><Icon name="carbon:network-3" size="sm" />Hub: <code>{host}</code></p>
{:else}
  <form class="hub" novalidate onsubmit={save}>
    {#if editing}
      <TextField id="hub-address" name="hubAddress" label="Hub address" type="url" autocomplete="off" bind:value={text} bind:input={field} error={problem}
        oninput={() => { if (phone) problem = undefined; }} onkeydown={keyed} />
      {#if phone}
        <div class="actions">
          <FormButton tone="ghost" reflow onclick={oncancel}>Cancel</FormButton>
          <FormButton type="submit" reflow>Save</FormButton>
        </div>
      {/if}
    {:else}
      <p class="line">
        <Icon name="carbon:network-3" size="sm" />Hub: <code>{host}</code>
        <!-- tabindex="0": WebKit skips plain buttons when Tab is pressed unless they are focusable (NAV-005). -->
        <button type="button" tabindex="0" data-change-hub-address onclick={() => { editing = true; }} {@attach press()}>Change hub address</button>
      </p>
    {/if}
  </form>
{/if}

<style>
  .hub {
    inline-size: 100%;
  }

  .hub:has(.actions) {
    scroll-margin-block: var(--space-1);
  }

  .actions {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2);
    margin-block-start: var(--space-2);
  }

  .line {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }

  code {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
    color: var(--text-secondary);
  }

  button {
    min-block-size: var(--target-min-touch);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--accent);
    font: inherit;
    cursor: pointer;
  }

  button:hover {
    background: var(--surface-raised);
    color: var(--accent-hover);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
