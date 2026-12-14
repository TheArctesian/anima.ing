<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Configuration, ConfigurationCalls } from './api';

  const { calls, applicationId, deviceId }: { calls: ConfigurationCalls; applicationId: string; deviceId: string } = $props();

  let reading = $state(false);
  let read = $state(false);
  let configuration = $state.raw<Configuration | null>(null);
  let refused = $state(false);

  async function observe(): Promise<void> {
    if (reading) return;
    reading = true;
    configuration = null;
    refused = false;
    const result = await calls.read(applicationId, deviceId);
    read = true;
    reading = false;
    if (!result.ok || (result.value !== null && (result.value.applicationId !== applicationId || result.value.deviceId !== deviceId))) {
      refused = true;
      return;
    }
    configuration = result.value;
  }

  type Policy = NonNullable<Configuration['recorded']>['services'][number]['restartPolicy'];
  function restart(policy: Policy): string {
    if (policy === null) return 'No declaration';
    switch (policy.mode) {
      case 'ALWAYS': return 'Always';
      case 'NO': return 'Never';
      case 'UNLESS_STOPPED': return 'Unless stopped';
      case 'ON_FAILURE':
        if (policy.failureLimit === '0') return 'On failure (no retry limit)';
        return policy.failureLimit === null ? 'On failure' : `On failure (${policy.failureLimit} retries)`;
    }
  }
</script>

<section class="configuration" aria-label="Recorded configuration" aria-busy={reading}>
  <div class="head">
    <span>Recorded configuration</span>
    <FormButton size="sm" tone="ghost" busy={reading} onclick={() => void observe()}>{read ? 'Read configuration again' : 'Read configuration'}</FormButton>
  </div>
  {#if reading}
    <p role="status">Reading recorded configuration…</p>
  {:else if refused}
    <p role="alert">The Hub could not verify configuration for this installation.</p>
  {:else if configuration?.state === 'RECORDED' && configuration.recorded !== null}
    {@const version = configuration.recorded}
    <p>Restart declarations from the last verified installation. Recorded <time datetime={version.recordedAt}>{new Date(version.recordedAt).toLocaleString()}</time>.</p>
    <p>Configuration version <code>{version.version}</code></p>
    <dl>
      {#each version.services as service (service.service)}
        <div><dt>{service.service}</dt><dd>{restart(service.restartPolicy)}</dd></div>
      {/each}
    </dl>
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
