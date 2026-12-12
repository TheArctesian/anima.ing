<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { watchSessionReset } from '$lib/access/session';
  import Draft from './Draft.svelte';
  import { restart, sameRecord, validId, verified } from './declaration';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Configuration, ConfigurationCalls } from './api';

  const { calls, applicationId, deviceId }: { calls: ConfigurationCalls; applicationId: string; deviceId: string } = $props();

  let reading = $state(false);
  let read = $state(false);
  let configuration = $state.raw<Configuration | null>(null);
  let message = $state('');
  let editing = $state(false);
  let comparing = $state(false);
  let compared = $state(false);
  let panel: HTMLElement;
  let generation = 0;

  function clear(): void {
    generation += 1;
    comparing = false;
    compared = false;
  }

  function reset(): void {
    clear();
    configuration = null;
    message = '';
    reading = read = editing = false;
  }

  onMount(() => watchSessionReset(reset));

  async function edit(open: boolean): Promise<void> {
    clear();
    editing = open;
    await tick();
    panel.querySelector<HTMLElement>(open ? 'select' : '.start button')?.focus();
  }

  async function readTarget() {
    return validId(applicationId) && validId(deviceId) ? calls.read(applicationId, deviceId) : null;
  }

  async function observe(service?: string): Promise<void> {
    clear();
    const request = generation;
    const original = configuration?.recorded;
    if (service === undefined) {
      reading = true;
      editing = false;
      configuration = null;
    } else comparing = true;
    message = '';
    const result = await readTarget();
    if (generation !== request) return;
    read = true;
    reading = comparing = false;
    if (!result?.ok || (result.value !== null && !verified(result.value, applicationId, deviceId))) {
      editing = false;
      configuration = null;
      message = 'The Hub could not verify configuration for this installation.';
      return;
    }
    const fresh = result.value?.recorded;
    if (service !== undefined && fresh) {
      if (!sameRecord(original, fresh) || !fresh.services.some((item) => item.service === service)) {
        editing = false;
        configuration = null;
        message = 'Configuration changed. Read it again and choose a service.';
        return;
      }
      compared = true;
    } else editing = false;
    configuration = result.value;
  }
</script>

<section bind:this={panel} class="configuration" aria-label="Recorded configuration" aria-busy={reading || comparing}>
  <div class="head">
    <span>Recorded configuration</span>
    <FormButton size="sm" tone="ghost" busy={reading} onclick={() => void observe()}>{read ? 'Read configuration again' : 'Read configuration'}</FormButton>
  </div>
  {#if reading}
    <p role="status">Reading recorded configuration…</p>
  {:else if message}
    <p role="alert">{message}</p>
  {:else if configuration?.state === 'RECORDED' && configuration.recorded !== null}
    {@const version = configuration.recorded}
    <p>Restart declarations from the last verified installation. Recorded <time datetime={version.recordedAt}>{new Date(version.recordedAt).toLocaleString()}</time>.</p>
    <p>Configuration version <code>{version.version}</code></p>
    <dl>
      {#each version.services as service (service.service)}
        <div><dt>{service.service}</dt><dd>{restart(service.restartPolicy)}</dd></div>
      {/each}
    </dl>
    {#if editing}
      <Draft record={version} {compared} {comparing} {clear} compare={(service) => void observe(service)} cancel={() => void edit(false)} />
    {:else}
      <div class="start"><FormButton size="sm" onclick={() => void edit(true)}>Compare a restart policy</FormButton></div>
    {/if}
  {:else if configuration?.state === 'RECONCILING'}
    <p role="status">Installation is being reconciled. A verified configuration is unavailable.</p>
  {:else if read}
    <p role="status">The Hub has no verified configuration for this installation.</p>
  {/if}
</section>

<style>
  .configuration {
    display: grid;
    gap: var(--space-2);
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-2);
    font-weight: var(--weight-medium);
  }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-16) * 3)), 1fr));
    gap: var(--space-2) var(--space-4);
  }

  dl, dd, p {
    margin: 0;
  }

  dt, p {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  dt, code {
    overflow-wrap: anywhere;
  }

  code {
    font-family: var(--font-mono);
  }
</style>
