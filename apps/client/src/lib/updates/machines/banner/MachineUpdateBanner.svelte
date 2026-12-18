<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import Icon from '$lib/icons/Icon.svelte';
  import { fade } from '$lib/motion/roles/transitions';
  import { press } from '$lib/motion/roles/press';
  import { machineUpdatesApi } from '../api';
  import { MachineUpdates } from '../machines.svelte';
  import { MACHINE_UPDATES_SECTION } from '../section';
  import { bannerLine } from './banner';

  /** The banner reads the hub again each 5 minutes: it is a pointer, and the section holds the live view. */
  const REREAD_MS = 300_000;

  const fleet = new MachineUpdates(machineUpdatesApi(useHub()));
  /** The version that the person closed; a newer release shows the banner again. */
  let closedFor = $state<string | null>(null);
  const line = $derived(fleet.updates === null ? null : bannerLine(fleet.machines, fleet.open, closedFor));

  $effect(() => {
    void fleet.load();
    const timer = setInterval(() => { void fleet.load(); }, REREAD_MS);
    return () => { clearInterval(timer); };
  });

  // eslint-disable-next-line svelte/no-navigation-without-resolve -- the path comes from resolve(); only the section anchor is added
  const review = (): Promise<void> => goto(`${resolve('/settings')}#${MACHINE_UPDATES_SECTION}`);
</script>

<!-- Always in the page, so screen readers announce it (UPD-004). -->
<div class="live" role="status">
  {#if line !== null}
    <div class="banner" transition:fade>
      <p>{line.text}</p>
      <FormButton onclick={review}>Review update</FormButton>
      <button type="button" class="close" aria-label="Close" title="Close" onclick={() => { closedFor = line.version; }} {@attach press()}>
        <Icon name="carbon:close" />
      </button>
    </div>
  {/if}
</div>

<style>
  .banner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-2);
    color: var(--text);
    font-family: var(--font-ui);
    font-size: var(--text-md);
  }

  p {
    margin: 0;
    font-size: var(--text-md);
  }

  .close {
    display: grid;
    place-items: center;
    box-sizing: border-box;
    inline-size: var(--space-8);
    block-size: var(--space-8);
    padding: 0;
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--text-secondary);
    font: inherit;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  .close:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .close:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
