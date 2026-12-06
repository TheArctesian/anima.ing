<script lang="ts">
  import { onMount, tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { useHub } from '$lib/hub/context';
  import { androidImages, simulatorApi, simulatorRuntimes, STAGE, type DeviceLease, type SimulatorRuntime } from '../../devices/api';
  import ConfirmPhoneCleanup from './ConfirmPhoneCleanup.svelte';
  import DeviceScreen from './DeviceScreen.svelte';

  const { onScreenshot, screenshotLabel }: {
    onScreenshot?: ((file: File) => string | null) | undefined;
    screenshotLabel?: string | undefined;
  } = $props();
  const api = simulatorApi(useHub());
  let leases = $state<readonly DeviceLease[]>();
  let runtimes = $state<readonly SimulatorRuntime[]>();
  let android = $state<ReturnType<typeof androidImages>>();
  let runtime = $state('');
  let model = $state('');
  let problem = $state('');
  let inventoryProblem = $state(false);
  let asking = $state(false);
  let requestId = $state<string>();
  let changing = $state<string>();
  let phoneStatus = $state('');
  let endedSummary = $state<HTMLElement>();
  let shownScreen = $state<string>();
  const choices = $derived(runtimes?.find((item) => item.value === runtime)?.devices ?? []);
  const active = $derived(leases?.filter((lease) => lease.stage !== 'ENDED') ?? []);
  const offered = $derived(!active.some((lease) => lease.heldByCaller === true && lease.platform === 'IOS'));
  const ended = $derived(leases?.filter((lease) => lease.stage === 'ENDED') ?? []);
  let mounted = false;
  let refreshId = 0;
  let inventoryId = 0;

  onMount(() => {
    mounted = true;
    void refresh();
    void loadInventory();
    const timer = setInterval(() => { if (active.length > 0) void refresh(); }, 2500);
    return () => {
      mounted = false;
      clearInterval(timer);
    };
  });

  async function refresh(): Promise<void> {
    const id = ++refreshId;
    const result = await api.list();
    if (!mounted || id !== refreshId) return;
    if (result.ok) leases = result.value.deviceLeases;
    else problem = result.error.code === 'FORBIDDEN'
      ? 'This sign-in cannot manage device leases.'
      : 'Device leases are unavailable from this hub.';
  }

  async function loadInventory(): Promise<void> {
    const id = ++inventoryId;
    const result = await api.inventory();
    if (!mounted || id !== inventoryId) return;
    const now = Date.now();
    inventoryProblem = !result.ok;
    runtimes = result.ok ? simulatorRuntimes(result.value, now) : [];
    android = result.ok ? androidImages(result.value, now) : undefined;
  }

  async function request(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (asking || !choices.some((choice) => choice.value === model)) return;
    requestId ??= crypto.randomUUID();
    asking = true;
    problem = '';
    const answer = await api.request(requestId, runtime, model);
    if (!mounted) return;
    asking = false;
    if (answer.ok) {
      requestId = undefined;
      await refresh();
    } else {
      showRequestFailure(answer.error.code);
    }
  }

  function showRequestFailure(code: string): void {
    if (code === 'CONFLICT' || code === 'VALIDATION' || code === 'FORBIDDEN') {
      requestId = undefined;
      problem = code === 'CONFLICT' ? 'This sign-in already has an iOS lease.' : 'The hub refused the simulator request.';
    } else {
      problem = 'The request may have reached the hub. Retry to check the same request.';
    }
  }

  async function change(lease: DeviceLease, intent: 'renew' | 'release'): Promise<void> {
    if (changing !== undefined) return;
    changing = lease.id;
    if (intent === 'release') shownScreen = undefined;
    problem = '';
    const answer = await api[intent](lease);
    if (!mounted) return;
    changing = undefined;
    if (!answer.ok) problem = intent === 'renew' ? 'The hub could not renew the lease.' : 'The hub could not confirm release.';
    await refresh();
  }

  async function phoneConfirmed(confirmed: DeviceLease): Promise<void> {
    refreshId += 1;
    leases = leases?.map((lease) => screenKey(lease) === screenKey(confirmed)
      ? { ...lease, attention: null }
      : lease);
    phoneStatus = 'Cleanup confirmed. The test phone can return to the pool.';
    await tick();
    if (mounted) endedSummary?.focus();
  }

  function screenKey(lease: DeviceLease): string {
    return `${lease.id}:${String(lease.generation)}`;
  }
</script>

<section class="devices" aria-label="Device workspace">
  <header>
    <h2>Test devices</h2>
    <FormButton size="sm" tone="ghost" onclick={() => { problem = ''; void refresh(); void loadInventory(); }}>Refresh</FormButton>
  </header>

  {#if problem !== ''}<p class="problem" role="alert">{problem}</p>{/if}
  {#if leases === undefined && problem === ''}<p role="status">Loading device leases…</p>{/if}

  {#if active.length > 0}
    <div class="list" aria-live="polite">
      {#each active as lease (lease.id)}
        <div class="lease">
          <strong>{lease.kind === 'SIMULATOR' ? 'iOS simulator' : lease.kind === 'EMULATOR' ? 'Android emulator' : 'Test phone'}</strong>
          <span>{STAGE[lease.stage]}{lease.estimateSeconds === null ? '' : ` · ${String(lease.estimateSeconds)}s remaining`}</span>
          {#if lease.holder?.displayName != null}<span>Held by {lease.holder.displayName}</span>{/if}
          {#if lease.endsAt !== null}<span>Expires {new Date(lease.endsAt).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })}</span>{/if}
          <div class="lease-actions">
            {#if lease.stage === 'READY' && lease.heldByCaller === true}<FormButton size="sm" disabled={changing !== undefined} onclick={() => void change(lease, 'renew')}>Renew</FormButton>{/if}
            {#if lease.stage === 'READY' && lease.kind === 'SIMULATOR'}
              <FormButton size="sm" tone="ghost" onclick={() => { shownScreen = shownScreen === screenKey(lease) ? undefined : screenKey(lease); }}>
                {shownScreen === screenKey(lease) ? 'Hide screen' : 'View screen'}
              </FormButton>
            {/if}
            {#if lease.stage !== 'RELEASING' && lease.stage !== 'RECLAIMING'}<FormButton size="sm" tone="ghost" disabled={changing !== undefined} onclick={() => void change(lease, 'release')}>Release</FormButton>{/if}
          </div>
          {#if lease.stage === 'READY' && lease.kind === 'EMULATOR'}<p>Screen streaming is unavailable for this Android emulator.</p>{/if}
          {#if lease.stage === 'READY' && lease.kind === 'SIMULATOR' && shownScreen === screenKey(lease)}
            {#key shownScreen}<DeviceScreen {lease} {onScreenshot} {screenshotLabel} />{/key}
          {/if}
        </div>
      {/each}
    </div>
  {/if}

  {#if runtimes !== undefined && runtimes.length > 0 && leases !== undefined && offered}
    <form onsubmit={(event) => void request(event)}>
      <label>iOS version
        <Select bind:value={runtime} disabled={requestId !== undefined} onchange={() => { model = ''; }}>
          <option value="">Choose a version</option>
          {#each runtimes as item (item.value)}<option value={item.value}>{item.label}</option>{/each}
        </Select>
      </label>
      <label>Simulator type
        <Select bind:value={model} disabled={runtime === '' || requestId !== undefined}>
          <option value="">Choose a device</option>
          {#each choices as choice (choice.value)}<option value={choice.value}>{choice.label}</option>{/each}
        </Select>
      </label>
      <FormButton size="sm" type="submit" tone="primary" disabled={model === '' || asking}>{requestId === undefined ? 'Request simulator' : asking ? 'Requesting…' : 'Retry request'}</FormButton>
    </form>
  {:else if inventoryProblem}
    <p>Device inventory is unavailable from this hub.</p>
  {:else if runtimes !== undefined && runtimes.length === 0}
    <p>No enrolled Mac has reported an available iOS simulator.</p>
  {/if}

  {#if android !== undefined && android.length > 0}
    <details>
      <summary>Installed Android system images ({android.length})</summary>
      <p>Android lease requests need a reported emulator type.</p>
      <ul>
        {#each android as image (image.value)}
          <li>{image.label} · {image.hosts === 1 ? '1 Linux machine' : `${String(image.hosts)} Linux machines`}</li>
        {/each}
      </ul>
    </details>
  {/if}

  {#if ended.length > 0}
    <details>
      <summary bind:this={endedSummary}>Ended leases ({ended.length})</summary>
      {#if phoneStatus !== ''}<p role="status">{phoneStatus}</p>{/if}
      <ul>
        {#each ended as lease (lease.id)}
          <li>{lease.kind === 'TEST_PHONE' ? 'Test phone' : lease.platform === 'IOS' ? 'iOS simulator' : 'Android emulator'}
            {#if lease.attention?.kind === 'WAITING_FOR_CONFIRMATION'} · Awaiting cleanup confirmation
              {#if lease.kind === 'TEST_PHONE' && lease.attention.reason === 'PHONE_CLEANUP_CONFIRMATION'}
                {#key lease.generation}<ConfirmPhoneCleanup {lease} onConfirmed={(confirmed) => void phoneConfirmed(confirmed)} />{/key}
              {/if}
            {:else if lease.attention?.reason === 'NO_WORKER'} · No eligible worker
            {:else if lease.attention?.kind === 'NEEDS_ATTENTION'} · Needs attention{/if}</li>
        {/each}
      </ul>
    </details>
  {/if}
</section>

<style>
  .devices {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    gap: var(--space-3);
    min-block-size: 0;
    min-inline-size: 0;
    padding: var(--space-3);
    overflow: auto;
    font-size: var(--code-text-meta);
    background: var(--surface-base);
  }

  header, .lease-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  h2, p { margin: 0; }
  h2 { font-size: var(--code-text-body); }
  p, .lease span { color: var(--text-secondary); }
  .problem { color: var(--text); }

  .list, .lease, form, label {
    display: grid;
    gap: var(--space-2);
  }

  .lease, form {
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
</style>
