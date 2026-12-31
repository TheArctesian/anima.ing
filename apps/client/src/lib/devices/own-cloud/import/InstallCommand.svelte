<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import type { Install } from '../api';

  interface Props {
    install: Install;
    /** The name of the server that the person signs in to. */
    server: string;
    ondone: () => void;
  }

  const { install, server, ondone }: Props = $props();
  let whole = $state(false);
  let open = $state(false);
  const until = $derived(new Date(install.expiresAt).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' }));
</script>

<div class="install">
  <p>Sign in to {server} as root, or as a user with sudo. Run the command there, and give it the install code when it asks. The code works once, until {until}.</p>
  <CopyText label="Command" text={install.line} shown={whole ? install.line : `${install.line.slice(0, 64)}…`} onfailed={() => { whole = true; }} />
  <CopyText label="Install code" text={install.code} shown={open ? install.code : '••••••••••••'} onfailed={() => { open = true; }} />
  <div class="actions">
    <FormButton size="sm" aria-expanded={whole} onclick={() => { whole = !whole; }}>{whole ? 'Shorten command' : 'Show whole command'}</FormButton>
    <FormButton size="sm" aria-expanded={open} onclick={() => { open = !open; }}>{open ? 'Hide code' : 'Show code'}</FormButton>
  </div>
  <p>It needs a 64-bit x86 Linux with systemd. It installs Anima for a user of its own, "anima", and leaves your programs alone.</p>
  <div class="actions">
    <FormButton tone="primary" onclick={ondone}>Done</FormButton>
  </div>
</div>

<style>
  .install {
    display: grid;
    gap: var(--space-3);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
