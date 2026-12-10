<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import { webViewShell } from '$lib/web-interfaces/shell/client-shell';
  import { localPreviewAddress } from './address';

  const { terminalPort, openBrowser = (address) => webViewShell().openSystemBrowser(address) }: {
    terminalPort?: string | undefined;
    openBrowser?: (address: string) => Promise<void>;
  } = $props();

  const id = $props.id();
  const portProblem = 'Enter a port from 1 to 65535 using digits only.';
  let port = $state(untrack(() => terminalPort ?? ''));
  let field = $state<HTMLInputElement>();
  let problem = $state('');
  let busy = $state(false);
  let active = true;
  const address = $derived(localPreviewAddress(port));

  $effect(() => {
    if (terminalPort !== undefined) field?.focus();
  });

  onDestroy(() => { active = false; });

  async function open(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy) return;
    if (address === null) {
      problem = portProblem;
      return;
    }
    busy = true;
    problem = '';
    try {
      await openBrowser(address);
    } catch {
      if (active) problem = 'The system browser could not open the preview. Try again.';
    } finally {
      if (active) busy = false;
    }
  }
</script>

<section class="preview" aria-labelledby="{id}-title">
  <header data-surface-subheader>
    <h2 id="{id}-title">Local preview</h2>
  </header>
  <form novalidate onsubmit={(event) => { void open(event); }}>
    <label for="{id}-port">Port</label>
    <input
      id="{id}-port"
      name="port"
      type="text"
      inputmode="numeric"
      autocomplete="off"
      spellcheck={false}
      aria-invalid={problem === portProblem}
      aria-describedby={problem === portProblem ? `${id}-help ${id}-problem` : `${id}-help`}
      bind:this={field}
      bind:value={port}
      oninput={() => (problem = '')}
      readonly={busy}
    />
    <p id="{id}-help">{port === terminalPort ? 'Port filled from a link in this thread’s terminal.' : 'Enter a port on this computer.'}</p>
    {#if address !== null}<p class="address">{address}</p>{/if}
    <button type="submit" aria-disabled={busy}>Open in browser</button>
    {#if problem !== ''}<p id="{id}-problem" role="alert">{problem}</p>{/if}
  </form>
</section>

<style>
  .preview {
    min-inline-size: 0;
    color: var(--text);
  }

  header {
    padding: var(--space-2) var(--space-3);
    border-block-end: var(--border-thin) solid var(--code-line);
  }

  h2, p {
    margin: 0;
  }

  h2 {
    font-size: var(--code-text-body);
    font-weight: var(--weight-medium);
  }

  form {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    padding: var(--space-3);
    font-size: var(--code-text-body);
  }

  input, button {
    min-block-size: var(--control-sm);
    max-inline-size: 100%;
    padding-inline: var(--space-2);
    color: inherit;
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    font: inherit;
  }

  input {
    inline-size: 8ch;
  }

  button[aria-disabled="true"] { opacity: var(--opacity-disabled); }

  input:focus-visible, button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  p {
    color: var(--text-secondary);
  }

  .address {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }

  p[role='alert'] {
    color: var(--status-down-text);
  }
</style>
