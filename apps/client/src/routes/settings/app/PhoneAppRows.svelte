<script lang="ts">
  import { isMobile } from '$lib/platform/mobile';
  import { capabilities } from '$lib/platform/platform';
  import DeleteAccount from './DeleteAccount.svelte';
  import PolicyRows from './PolicyRows.svelte';

  interface Props {
    /** Whether Anima.ing runs the hub: only then does the hub belong to an Anima.ing account. */
    hosted: boolean;
  }

  const { hosted }: Props = $props();
  const { keyStore, accountSession } = capabilities();
</script>

<!-- The app of a phone or a tablet; an iPad has the wide layout, so the layout does not decide (R-701). -->
{#if keyStore && isMobile(navigator)}<PolicyRows />{/if}
{#if hosted && accountSession}<DeleteAccount />{/if}
