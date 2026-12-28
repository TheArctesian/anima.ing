<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { ExitKey } from './exit-key.svelte';

  const { exitKey }: { exitKey: ExitKey } = $props();
  let token = $state('');

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!exitKey.busy && token.trim() !== '' && (await exitKey.save(token.trim()))) token = '';
  }
</script>

<!-- The same provider also rents the VPN exits of this computer (ITG-015). -->
<h4>VPN exits on this computer</h4>
{#if exitKey.saved}
  <p>This computer has a key for VPN exits in its keychain.{exitKey.needed ? ' An order that Anima deletes by itself still needs it.' : ''}</p>
  <div><FormButton size="sm" tone="danger" busy={exitKey.busy} aria-disabled={exitKey.needed} onclick={() => void exitKey.forget()}>Forget the key</FormButton></div>
{:else}
  <form onsubmit={save} novalidate autocomplete="off">
    <Field label="API key for VPN exits" constraint="It stays in the keychain of this computer. The hub never gives its own key back, so enter it here if you connected the account before.">
      {#snippet children(link)}<Input {...link} type="password" autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={token} />{/snippet}
    </Field>
    <div><FormButton type="submit" busy={exitKey.busy} aria-disabled={token.trim() === ''}>Save on this computer</FormButton></div>
  </form>
{/if}
{#if exitKey.problem !== ''}<p class="fault" role="alert">{exitKey.problem}</p>{/if}

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  h4,
  p {
    margin: 0;
    font-size: var(--text-sm);
  }

  h4 {
    font-weight: var(--weight-medium);
  }

  p {
    color: var(--text-secondary);
  }

  .fault {
    color: var(--status-down-text);
  }
</style>
