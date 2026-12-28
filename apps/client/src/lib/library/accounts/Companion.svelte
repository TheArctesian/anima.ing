<script lang="ts">
  import { untrack } from 'svelte';
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import Disclosure from '$lib/forms/disclosure/Disclosure.svelte';
  import { meaningOf, type ReadingAccount } from './providers';

  const { account }: { account: ReadingAccount } = $props();
  const command = $derived(`node --experimental-strip-types apps/client/browser/library/companion.ts ${account.id}`);
  let open = $state(untrack(() => meaningOf(account).attention));
</script>

<!-- The companion reads a service that has no feed, in a browser of its own on the person's computer. -->
<Disclosure label={account.state === 'local-expired' ? 'Sign in again' : 'Local sync setup'} bind:open>
  <div>
    <p>Run this from the Anima checkout, with a signed-in Anima CLI and Playwright Chromium. Sign in to {account.provider} in the new window.</p>
    <CopyText label="Setup command" text={account.state === 'local-retry' ? `${command} --login` : command} />
    {#if account.provider === 'Audible'}
      <p>Do you use audible-cli? Add <code>--audible PROFILE</code> to the command in place of the browser sign-in, with the name of your local profile. Disconnect leaves that profile in place.</p>
    {/if}
    <p>Keep the companion running: it reads every six hours. Your browser session stays on this computer.</p>
    <p>Before you disconnect, keep this command. It removes the local profile of the companion.</p>
    <CopyText label="Command that removes the local profile" text={`${command} --forget`} />
  </div>
</Disclosure>

<style>
  div {
    display: grid;
    gap: var(--space-2);
    min-inline-size: 0;
    padding-block: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
