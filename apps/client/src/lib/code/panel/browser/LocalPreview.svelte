<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import { capabilities } from '$lib/platform/platform';
  import { serverLine } from '../../details/labels';
  import type { Server } from '../../details/model';
  import type { SendPreview } from '../../composer/context/preview-evidence';
  import LocalEmbeddedView from './embedded/LocalEmbeddedView.svelte';
  import { webViewShell } from '$lib/web-interfaces/shell/client-shell';
  import { localPreviewAddress } from './address';
  import type { LocalPreviewObservation } from './embedded/observations';
  import { rememberPreview, rememberedPreview, type LocalPreviewOwner } from './embedded/memory';

  const { owner, terminalPort, openPort, servers = [], sideThread, onCapture, onObservation, ownerIsCurrent = () => true, openBrowser = (address) => webViewShell().openSystemBrowser(address) }: {
    owner?: LocalPreviewOwner | undefined;
    sideThread?: string | undefined;
    onCapture?: SendPreview | undefined;
    onObservation?: ((observed: LocalPreviewObservation) => void) | undefined;
    servers?: readonly Server[];
    ownerIsCurrent?: () => boolean;
    terminalPort?: string | undefined;
    openPort?: number | undefined;
    openBrowser?: (address: string) => Promise<void>;
  } = $props();

  const id = $props.id();
  const portProblem = 'Enter a port from 1 to 65535 using digits only.';
  let embedded = $state<string>();
  let focusAddress = $state(false);
  let port = $state(untrack(() => openPort === undefined ? terminalPort ?? (rememberedPreview(owner).port ?? '') : String(openPort)));
  let field = $state<HTMLInputElement>();
  let problem = $state('');
  let busy = $state(false);
  let active = true;
  const address = $derived(localPreviewAddress(port));
  const canEmbed = $derived(owner !== undefined && capabilities().webViewTabs);

  $effect(() => {
    if (terminalPort !== undefined) field?.focus();
  });

  onMount(() => {
    if (openPort === undefined) return;
    if (canEmbed) openEmbedded();
    else field?.focus();
  });

  onDestroy(() => { active = false; });

  function chooseServer(server: Server): void {
    if (busy || !servers.includes(server)) return;
    port = String(server.port);
    if (canEmbed) openEmbedded(true);
    else void openExternal();
  }

  function openEmbedded(focus = false): void {
    if (!ownerIsCurrent()) return;
    if (address === null) { problem = portProblem; return; }
    problem = '';
    rememberPreview(owner, { port });
    focusAddress = focus;
    embedded = address;
  }

  async function openExternal(): Promise<void> {
    if (busy || !ownerIsCurrent()) return;
    if (address === null) {
      problem = portProblem;
      return;
    }
    busy = true;
    problem = '';
    const selected = owner;
    const requestedPort = port;
    try {
      await openBrowser(address);
      if (active && selected === owner) {
        rememberPreview(selected, { port: requestedPort });
        onObservation?.({ port: Number(requestedPort), phase: 'opened_externally' });
      }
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
  {#if embedded !== undefined && owner !== undefined}
    <LocalEmbeddedView address={embedded} {focusAddress} {owner} {onCapture} {sideThread} {onObservation} onClose={() => (embedded = undefined)} />
  {:else}
  <form novalidate onsubmit={(event) => {
    event.preventDefault();
    if (canEmbed) openEmbedded();
    else void openExternal();
  }}>
    {#if servers.length > 0}
      <ul class="servers" aria-label="Local servers">
        {#each servers as server (server.id)}
          <li>
            <button type="button" aria-label={`Open port ${String(server.port)} ${canEmbed ? 'in preview' : 'in browser'}`} disabled={busy}
              onclick={() => chooseServer(server)}>:{server.port}</button>
            <span>{serverLine(server)}</span>
          </li>
        {/each}
      </ul>
    {/if}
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
    <div class="actions">
      {#if canEmbed}<button type="submit" disabled={busy}>Open in Code</button>{/if}
      <button type={canEmbed ? 'button' : 'submit'} aria-disabled={busy}
        onclick={() => { if (canEmbed) void openExternal(); }}>Open in browser</button>
    </div>
    {#if problem !== ''}<p id="{id}-problem" role="alert">{problem}</p>{/if}
  </form>
  {/if}
</section>

<style>
  .preview {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-block-size: 0;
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

  .servers { display: grid; gap: var(--space-1); list-style: none; margin: 0; padding: 0; }
  .servers li { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-1) var(--space-2); }
  .servers span { color: var(--text-secondary); font-size: var(--code-text-meta); }

  .actions { display: flex; flex-wrap: wrap; gap: var(--space-2); }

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
