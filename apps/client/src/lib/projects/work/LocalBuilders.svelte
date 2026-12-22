<script lang="ts">
  import { onMount } from 'svelte';
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { ForgeApi } from '../forge/api';

  const { api }: { api: ForgeApi } = $props();
  let policy = $state<Awaited<ReturnType<ForgeApi['builders']>>>(null);
  let saving = $state(false);
  let problem = $state(false);
  const machines = $derived(policy?.machines ?? []);
  const included = $derived(machines.filter((mac) => mac.included).length);

  onMount(() => {
    void api.builders().then((value) => { policy = value; }).catch(() => { policy = null; });
  });

  async function enable(): Promise<void> {
    if (saving || !policy || policy.enabled) return;
    saving = true;
    problem = false;
    try {
      if (await api.enableBuilders()) {
        const confirmed = await api.builders();
        if (confirmed?.enabled) {
          policy = confirmed;
          return;
        }
      }
      problem = true;
    } catch {
      problem = true;
    } finally {
      saving = false;
    }
  }
</script>

{#if policy}
  <section aria-label="Local GitHub Actions builders">
    <div>
      <strong>Use your Macs for GitHub Actions</strong>
      {#if policy.enabled}
        <p role="status">Local builders enabled · {included} of {machines.length} {machines.length === 1 ? 'Mac' : 'Macs'} included.</p>
      {:else}
        <p>Include eligible Macs across your account, now and in the future. Excluded Macs stay excluded.</p>
      {/if}
      <p>Only the private test workflow can use these builders today. Your repository workflows stay unchanged.</p>
      {#if problem}<p role="alert">Could not verify the change. Check Account settings or try again.</p>{/if}
    </div>
    {#if policy.enabled}
      <a href={resolve('/settings')}>Manage machines</a>
    {:else}
      <FormButton size="sm" busy={saving} pendingLabel="Enabling…" onclick={() => void enable()}>Enable local builders</FormButton>
    {/if}
  </section>
{/if}

<style>
  section {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-3);
    padding: var(--space-4);
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  div { flex: 1 1 18rem; }
  strong { font-size: var(--text-sm); }
  p { margin: var(--space-1) 0 0; color: var(--text-secondary); font-size: var(--text-xs); }
  [role='alert'] { color: var(--status-warning-text); }
  a { font-size: var(--text-sm); }
</style>
