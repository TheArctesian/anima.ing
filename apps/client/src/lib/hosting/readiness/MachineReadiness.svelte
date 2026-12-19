<script lang="ts">
  import { resolve } from '$app/paths';
  import { thisComputerDevice } from '$lib/desktop/daemon/state.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { WORK_CARD } from '$lib/devices/work/place';
  import type { Machine } from '../api';
  import type { MachinePageStore } from '../machines/page.svelte';
  import { LINUX_ONLY, advertisementNext } from './advertisement';
  import { composeAdvertisement, refusalCode, savedSetupText, staleNeedLine, versionDetail } from './observations';

  const { machine, store }: { machine: Machine; store: MachinePageStore } = $props();
  const docker = $derived(store.applications.places.find((place) => place.id === machine.id));
  const version = $derived(versionDetail(store.version));
  const needLine = $derived(staleNeedLine(store.version, machine.name, thisComputerDevice.id));
  const tools = $derived(store.tools);
  const targets = $derived(store.targets);
  const devicePath = $derived(`/devices/${encodeURIComponent(machine.id)}` as const);
  // The Hub lists no advertisement for a machine whose Hub work switch is off, so its operator acts first.
  const hubWorkOff = $derived(machine.work?.onInHub === false);
  const advertisement = $derived(advertisementNext(machine, targets, tools));
</script>

<section aria-labelledby="readiness" class="panel">
  <header>
    <h3 id="readiness">Hosting readiness</h3>
    <FormButton size="sm" tone="ghost" icon="carbon:renew" busy={store.status === 'loading'} onclick={() => void store.load()}>Refresh readiness</FormButton>
  </header>
  {#if machine.androidNode}
    <dl>
      <div>
        <dt>Android node</dt>
        <dd>Start or stop one workload on this device in Settings → Runner capabilities.</dd>
        <dd class="secondary">Workloads use the paired link on port 47102. Docker and Compose installs require a separate host.</dd>
      </div>
      <div>
        <dt>Alpine Linux jobs</dt>
        {#if tools === null}<dd>Reading inventory…</dd>
        {:else if !tools.ok}<dd>Inventory unavailable · {tools.error.message}</dd>
        {:else if tools.value === null}<dd>No inventory received</dd>
        {:else}
          {@const runtime = tools.value.tools.find((tool) => tool.name === 'proot' && tool.usable)}
          <dd>{runtime ? `PRoot ${runtime.version ?? ''} reported · gzip, line count and sort` : 'PRoot not reported'}</dd>
          <dd class="secondary">Last inventory <time datetime={tools.value.foundAt}>{tools.value.foundAt}</time></dd>
        {/if}
      </div>
    </dl>
  {:else}
    <dl>
      <div>
        <dt>Saved SSH setup</dt>
        <dd>{savedSetupText(machine.setup)}</dd>
        {#if store.dockerSetupProblem !== null}
          <dd class="next">Hub operator · <a href={resolve(`${devicePath}?tab=settings&section=ssh`)}>Open SSH settings</a></dd>
        {/if}
      </div>
      <div class:failed={docker?.status === 'failed' || store.dockerSetupProblem !== null}>
        <dt>Docker access</dt>
        {#if store.dockerSetupProblem !== null}<dd>Not checked</dd>
        {:else if docker?.status === 'ready'}<dd>Docker readable · {docker.containers.length} containers</dd>
        {:else if docker?.status === 'failed'}
          <dd>{docker.problemCode} · {docker.problem}</dd>
          <dd class="next">Hub operator · <a href={resolve(`${devicePath}?tab=settings&section=test`)}>Open device connection check</a>, then ask the machine owner to verify Docker access.</dd>
        {:else}<dd>Reading Docker…</dd>{/if}
      </div>
      <div>
        <dt>Compose advertisement</dt>
        <dd>{composeAdvertisement(targets, machine.id)}</dd>
        {#if targets !== null && !targets.ok}<dd class="secondary">{refusalCode(targets.error)} · {targets.error.message}</dd>{/if}
        {#if advertisement.hubWorkOff}<dd class="secondary">The Hub lists no advertisement while its work setting for this device is off.</dd>
        {:else if advertisement.machineOwner}<dd class="next">Machine owner · Check Hosting and the applications program on this machine.</dd>{/if}
        {#if advertisement.linuxOnly}<dd class="secondary">{LINUX_ONLY}</dd>{/if}
      </div>
      <div>
        <dt>Work controls</dt>
        {#if machine.work == null}<dd>No work report</dd>
        {:else}
          <dd>Device {machine.work.onAtMachine ? 'on' : 'off'} · Hub {machine.work.onInHub ? 'on' : 'off'}</dd>
          {#if hubWorkOff}
            <dd class="next">Hub operator · <a href={resolve(`${devicePath}#${WORK_CARD}`)}>Review device work settings</a></dd>
          {/if}
          {#if machine.work.heldOffUntil != null}<dd class="secondary">Hold until <time datetime={machine.work.heldOffUntil}>{machine.work.heldOffUntil}</time></dd>{/if}
        {/if}
      </div>
      <div>
        <dt>Daemon tool probe</dt>
        {#if tools === null}<dd>Reading probe…</dd>
        {:else if !tools.ok}<dd>{refusalCode(tools.error)} · {tools.error.message}</dd>
        {:else if tools.value === null}<dd>No tool report</dd>
        {:else}
          {#each tools.value.tools as tool (tool.name)}
            <dd>{tool.name} · {tool.usable ? (tool.version ?? 'Usable') : (tool.reason ?? 'Unusable')}</dd>
          {:else}<dd>Neither Docker nor Podman reported</dd>{/each}
          <dd class="secondary"><time datetime={tools.value.foundAt}>{tools.value.foundAt}</time></dd>
        {/if}
      </div>
      <div>
        <dt>Daemon version at last check</dt>
        <dd>{version.text}</dd>
        {#if version.code}<dd class="secondary"><code>{version.code}</code></dd>{/if}
        {#if needLine !== null}<dd class="secondary">{needLine}</dd>{/if}
      </div>
    </dl>
  {/if}
</section>

<style>
  .panel { container-type: inline-size; min-inline-size: 0; }
  header {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-2);
  }
  h3 { margin: 0; font-size: var(--text-lg); font-weight: var(--weight-medium); }
  dl { margin: var(--space-2) 0 0; }
  dl div { display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 3fr); gap: var(--space-1) var(--space-3); padding-block: var(--space-2); }
  dt { color: var(--text-secondary); }
  dd { grid-column: 2; margin: 0; overflow-wrap: anywhere; text-align: end; font-weight: var(--weight-medium); }
  .failed dt { color: var(--status-warning-text); }
  .secondary code { font-size: var(--text-xs); }
  .next, .secondary { font-size: var(--text-sm); font-weight: var(--weight-regular); color: var(--text-secondary); }
  .next a { color: var(--accent); }
  @container (width < 24rem) {
    dl div { display: block; }
    dd { text-align: start; }
  }
</style>
