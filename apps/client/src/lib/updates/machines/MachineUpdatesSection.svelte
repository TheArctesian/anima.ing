<script lang="ts">
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import Icon from '$lib/icons/Icon.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { machineUpdatesApi } from './api';
  import AutomaticRows from './automatic/AutomaticRows.svelte';
  import { MachineUpdates } from './machines.svelte';
  import MachineRows from './rows/MachineRows.svelte';
  import RolloutPanel from './rollout/RolloutPanel.svelte';
  import { offerFor, takeLine } from './start/offer';
  import StartConfirm from './start/StartConfirm.svelte';
  import { releaseHostLines, versionsSentence } from './words';

  interface Props {
    /** The hub runs on this computer: it updates with the application (ROL-020). */
    localHub: boolean;
    /** The clock, for the time to the next step. */
    now?: () => Date;
  }

  const { localHub, now = () => new Date() }: Props = $props();
  const fleet = new MachineUpdates(machineUpdatesApi(useHub()));
  let clock = $state(untrack(() => now()));
  let confirming = $state(false);
  let retrying = $state(false);
  const updates = $derived(fleet.updates);
  const offer = $derived(offerFor(fleet.machines, fleet.open));
  const hostLines = $derived(releaseHostLines(updates?.releaseHost ?? null));

  // The hub's answer is read at once, after a change of settings, and again while the section is open: each 15 s with a rollout, else each minute.
  $effect(() => {
    void fleet.load();
    const refresh = () => { void fleet.load(); };
    window.addEventListener('anima-hub-settings-applied', refresh);
    return () => window.removeEventListener('anima-hub-settings-applied', refresh);
  });
  $effect(() => {
    const every = fleet.open === null ? 60_000 : 15_000;
    const timer = setInterval(() => {
      clock = now();
      void fleet.load();
    }, every);
    return () => { clearInterval(timer); };
  });

  async function retry(): Promise<void> {
    if (retrying) return;
    retrying = true;
    try {
      await fleet.load();
    } finally {
      retrying = false;
    }
  }
</script>

{#if updates === null}
  <div class="note">
    {#if fleet.loadFailed}
      <span class="mark"><Icon name="carbon:warning" size="sm" /></span>
      <p role="alert">Could not load the updates of the machines.</p>
      <FormButton tabindex={0} aria-disabled={retrying} aria-busy={retrying} onclick={retry}>Retry</FormButton>
    {:else}
      <p>Loading the updates of the machines.</p>
    {/if}
  </div>
{:else}
  <SettingRow label="Hub">
    {#snippet hint()}
      <p class="hint">{localHub ? 'The hub updates with the application on this computer.' : 'The hub does not update from here.'}</p>
    {/snippet}
    <span>{updates.hubVersion === null ? 'Version not known' : `Anima ${updates.hubVersion}`}</span>
  </SettingRow>
  <SettingRow label="Checked releases">
    {#snippet hint()}
      <p class="hint">
        {updates.releases.length === 0 ? 'The hub holds no checked release.' : updates.releases.map((release) => `${release.version} for ${release.target}`).join(', ')}
      </p>
    {/snippet}
    <span></span>
  </SettingRow>
  <SettingRow label="Versions in use">
    {#snippet hint()}<p class="hint">{versionsSentence(updates.versionsInUse)}</p>{/snippet}
    <span></span>
  </SettingRow>
  {#if hostLines.length > 0}
    <SettingRow label="Release host">
      {#snippet hint()}
        {#each hostLines as line (line)}<p class="hint">{line}</p>{/each}
      {/snippet}
      <span></span>
    </SettingRow>
  {/if}

  {#if fleet.rollout !== null}
    <RolloutPanel
      rollout={fleet.rollout}
      machines={fleet.machines}
      setting={updates.setting}
      now={clock}
      pause={fleet.pause}
      stop={fleet.stop}
      rollBack={fleet.rollBack}
    />
  {/if}
  {#if offer !== null}
    <SettingRow label="Update machines">
      {#snippet hint()}<p class="hint">{takeLine(offer)}</p>{/snippet}
      <FormButton tone="primary" onclick={() => { confirming = true; }}>Update machines</FormButton>
    </SettingRow>
    <StartConfirm open={confirming} {offer} plan={fleet.plan} start={fleet.start} onClose={() => { confirming = false; }} />
  {/if}

  <MachineRows machines={fleet.machines} hold={fleet.hold} tryAgain={fleet.tryAgain} />
  <AutomaticRows setting={updates.setting} save={fleet.setSetting} />
{/if}

<style>
  .note {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--space-8);
    padding: var(--space-3) var(--space-4);
  }

  .mark {
    display: inline-flex;
    color: var(--status-down);
  }

  .note p {
    flex: 1 1 0;
    min-inline-size: 0;
    margin: 0;
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
  }
</style>
