<script lang="ts">
  import { onMount, tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import { MODEL_WORK_STOPS } from '$lib/model-copies/rows';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import type { ComputePolicy, ComputePolicyCalls, ComputePolicyInput } from './api';
  import PolicyForm from './PolicyForm.svelte';

  const { deviceId, calls }: { deviceId: string; calls: ComputePolicyCalls } = $props();
  let read = $state.raw<HubResult<ComputePolicy | null> | null>(null);
  let editing = $state(false);
  let saving = $state(false);
  let problem = $state('');
  let saved = $state(false);
  let actions = $state<HTMLElement>();
  let heading: HTMLHeadingElement;
  let form = $state<HTMLElement>();

  onMount(() => { void load(); });

  async function load(): Promise<void> {
    read = null;
    saved = false;
    read = await calls.show(deviceId);
  }

  function reread(): void {
    // The read action disappears while the policy loads.
    heading.focus();
    void load();
  }

  async function edit(): Promise<void> {
    saved = false;
    problem = '';
    editing = true;
    await tick();
    form?.querySelector('input')?.focus();
  }

  async function close(restoreFocus = true): Promise<void> {
    editing = false;
    if (!restoreFocus) return;
    await tick();
    actions?.querySelector<HTMLButtonElement>('button')?.focus();
  }

  async function save(input: ComputePolicyInput): Promise<void> {
    saving = true;
    problem = '';
    const result = await calls.set(deviceId, input);
    saving = false;
    if (!result.ok) {
      problem = result.error.message;
    } else if (result.value.device.id !== deviceId) {
      problem = 'The hub returned a different machine. Read its policy again.';
    } else {
      read = result;
      saved = true;
      // A slow save may finish after the user has moved to another control.
      const active = document.activeElement;
      await close(active === document.body || form?.contains(active) === true);
    }
  }
</script>

<section class="policy" aria-labelledby="machine-compute">
  <header>
    <h3 id="machine-compute" tabindex="-1" bind:this={heading}>Compute policy</h3>
    {#if read?.ok === true && read.value !== null && !editing}
      <div class="actions" bind:this={actions}>
        <FormButton size="sm" onclick={() => void edit()}>Edit policy</FormButton>
        <FormButton size="sm" tone="ghost" onclick={reread}>Refresh</FormButton>
      </div>
    {/if}
  </header>
  {#if read === null}
    <LoadingState label="Reading compute policy" />
  {:else if !read.ok}
    <p role="alert">{read.error.message}</p>
    <div><FormButton size="sm" onclick={reread}>Read again</FormButton></div>
  {:else if read.value === null}
    <p>The hub has no compute policy to show for this machine.</p>
    <div><FormButton size="sm" onclick={reread}>Read again</FormButton></div>
  {:else}
    {@const policy = read.value}
    <div class="state">
      <strong>{policy.takesModelWork ? 'Takes model work' : 'Model work paused'}</strong>
      {#if policy.stopReason !== null}<span>{MODEL_WORK_STOPS[policy.stopReason]}</span>{/if}
      {#if policy.stopReason === 'SWITCH_OFF'}<span>Change Takes work on this machine.</span>{/if}
      {#if policy.isDefault}<span>Hub default</span>{/if}
    </div>
    {#if editing}
      <div bind:this={form}>
        <PolicyForm {policy} busy={saving} {problem} oncancel={() => void close()} onsave={(input) => void save(input)} />
      </div>
    {:else}
      <dl>
        <div><dt>Memory share</dt><dd>{policy.memorySharePercent}%</dd></div>
        <div><dt>Disk share</dt><dd>{policy.diskSharePercent}%</dd></div>
        <div>
          <dt>Quiet hours</dt>
          <dd>
            {#if policy.quietHours === null}
              None set
            {:else}
              {policy.quietHours.start}–{policy.quietHours.end} · {#each policy.quietHours.timeZone.split('/') as part, index (index)}{#if index > 0}/<wbr />{/if}{part}{/each}
            {/if}
          </dd>
        </div>
        <div><dt>Power</dt><dd>{policy.mainsOnly ? 'Mains only' : 'Any power source'}</dd></div>
        <div><dt>Operator activity</dt><dd>{policy.idleOnly ? 'Idle only' : 'Active or idle'}</dd></div>
        <div><dt>Model placement</dt><dd>{policy.localOnly ? 'Local only' : 'Automatic with trusted peers'}</dd></div>
      </dl>
      {#if saved}<p role="status">Policy saved.</p>{/if}
    {/if}
  {/if}
</section>

<style>
  .policy {
    display: grid;
    gap: var(--space-3);
    min-inline-size: 0;
    margin-block: var(--space-4);
    padding: var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
    font-size: var(--text-sm);
  }

  header,
  .actions,
  .state {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-2) var(--space-3);
  }

  header {
    align-items: center;
    justify-content: space-between;
  }

  h3,
  p {
    margin: 0;
  }

  h3 {
    font-size: var(--text-md);
  }

  .state,
  dt {
    color: var(--text-secondary);
  }

  strong {
    color: var(--text);
    font-weight: var(--weight-medium);
  }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 7.25rem), 1fr));
    gap: var(--space-3);
    margin: 0;
  }

  dd {
    margin: var(--space-1) 0 0;
    overflow-wrap: anywhere;
  }
</style>
