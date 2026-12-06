<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import { simulatorApi, type DeviceLease } from '../../devices/api';

  const { lease, onConfirmed }: { lease: DeviceLease; onConfirmed: (lease: DeviceLease) => void } = $props();
  const api = simulatorApi(useHub());
  let open = $state(false);
  let waiting = $state(false);
  let problem = $state('');
  let active = true;
  let actions: HTMLDivElement | undefined;

  onDestroy(() => { active = false; });

  async function review(show: boolean): Promise<void> {
    open = show;
    problem = '';
    await tick();
    if (active) actions?.querySelector('button')?.focus();
  }

  async function confirm(): Promise<void> {
    if (waiting || !open) return;
    const selected = lease;
    waiting = true;
    problem = '';
    const result = await api.confirmPhoneCleanup(selected);
    if (!active) return;
    waiting = false;
    if (!result.ok) {
      problem = result.error.code === 'FORBIDDEN'
        ? 'The account operator must confirm cleanup.'
        : 'Cleanup confirmation is unverified. Retry or refresh the lease list.';
      return;
    }
    const updated = result.value.confirmDeviceLeasePhoneCleanup;
    if (updated.id !== selected.id || updated.generation !== selected.generation
        || updated.stage !== 'ENDED' || updated.attention !== null) {
      problem = 'The hub did not confirm this lease. Refresh the lease list.';
      return;
    }
    onConfirmed(selected);
  }
</script>

<div class="actions" bind:this={actions}>
  {#if open}
    <p>Confirm that cleanup was checked{lease.displayName === null ? '' : ' for ' + lease.displayName}. This returns the test phone to the pool.</p>
    <FormButton size="sm" tone="ghost" aria-disabled={waiting} onclick={() => void review(false)}>Cancel</FormButton>
    <FormButton size="sm" busy={waiting} onclick={() => void confirm()}>{waiting ? 'Confirming…' : 'Confirm cleanup'}</FormButton>
    {#if problem !== ''}<p role="alert">{problem}</p>{/if}
  {:else}
    <FormButton size="sm" tone="ghost" onclick={() => void review(true)}>Review cleanup</FormButton>
  {/if}
</div>

<style>
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  p {
    flex-basis: 100%;
    margin: 0;
  }
</style>
