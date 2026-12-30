<script lang="ts">
  import type { Snippet } from 'svelte';
  import StatePill from '$lib/builds/view/card/StatePill.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Disclosure from '$lib/forms/disclosure/Disclosure.svelte';
  import type { DaemonInstall } from '../install.svelte';
  import type { ThisComputerInstall } from '../this-computer.svelte';
  import Tile from './Tile.svelte';
  import { olderLine, standing } from './standing';

  interface Props {
    deviceName: string;
    install: DaemonInstall;
    here: ThisComputerInstall;
    onRepaired: () => void;
    onLeave: () => void;
    /** Kept by the panel, so a return from the install command finds it as it was. */
    byHand: boolean;
    /** The Code tools of this computer: a tile, and the row that it opens. */
    tools?: Snippet | undefined;
    /** The choice and the button that make an install command. */
    command: Snippet;
  }

  let { deviceName, install, here, onRepaired, onLeave, byHand = $bindable(), tools, command }: Props = $props();

  const now = $derived(standing(install, here.older));
  const version = $derived(install.status?.daemonVersion ?? here.older?.installed ?? null);
  /** The repair is in plain sight only when something is wrong; else it waits in the foot. */
  const broken = $derived(here.offered && !install.revoked && !install.waiting && (Boolean(here.older) || install.status?.metricsStale === true));
  const tiles = $derived((now.metrics === null ? 0 : 2) + (tools === undefined ? 0 : 1));

  async function repair(): Promise<void> {
    if (await here.install()) onRepaired();
  }
</script>

{#snippet repairButton(tone: 'primary' | 'secondary')}
  <FormButton {tone} onclick={() => void repair()} aria-disabled={here.busy} aria-busy={here.busy}>
    {here.busy ? 'Repairing…' : 'Repair daemon'}
  </FormButton>
{/snippet}
{#snippet repairWords()}
  <p>Repair signs in again and restarts the daemon. Code sessions on this computer end.</p>
{/snippet}
{#snippet repairError()}
  {#if here.error !== null}<p role="alert">{here.error}</p>{/if}
{/snippet}

{#snippet versionWords()}
  {#if version === null}
    <span>The daemon has not reported its version.</span>
  {:else if here.older}
    <span>{here.older.app} is not installed</span>
  {:else if here.offered && here.older === null}
    <span><span class="fresh">Up to date</span> · updates with the app</span>
  {:else}
    <span>Reported by {deviceName}</span>
  {/if}
{/snippet}

<div class="card">
  <div class="head {now.chip?.tone ?? ''}">
    {#if now.chip !== null}<StatePill word={now.chip.word} tone={now.chip.tone} />{/if}
    <div class="words">
      {#if now.line !== null}
        <p role={install.status === null ? undefined : 'status'}>{now.line}</p>
      {:else if here.older}
        <p class="reason">{olderLine(here.older)}</p>
      {:else}
        <p>Sends metrics from {here.offered ? 'this computer' : deviceName} and runs Code sessions started from your other devices.</p>
      {/if}
      {#if broken}
        {@render repairWords()}
        {@render repairError()}
      {/if}
    </div>
    {#if broken}{@render repairButton('primary')}{/if}
  </div>

  {#if tiles > 0}
    <div class="tiles" style:--tiles={tiles} style:--narrow={Math.min(tiles, 2)}>
      {#if now.metrics !== null}
        <Tile label="Metrics" value={now.metrics.value} detail={now.metrics.detail} live />
        <Tile label="Version" value={version ?? 'Not known'} detail={versionWords} />
      {/if}
      {@render tools?.()}
    </div>
  {/if}

  <div class="foot">
    <Disclosure label={!here.offered ? 'Install again' : broken ? 'Set up by hand' : 'Repair or set up by hand'} level={4} plain bind:open={byHand}>
      <div class="ways">
        {#if here.offered && !broken}
          <div class="way">
            {@render repairWords()}
            {@render repairError()}
            {@render repairButton('secondary')}
          </div>
        {/if}
        <div class="way">{@render command()}</div>
      </div>
    </Disclosure>
    <div class="leave">
      <FormButton tone="danger" size="sm" onclick={onLeave}>{here.offered ? 'Unenroll' : 'Revoke daemon'}</FormButton>
    </div>
  </div>
</div>

<style>
  .card {
    container-type: inline-size;
    box-sizing: border-box;
    inline-size: 100%;
    min-inline-size: 0;
    overflow: hidden;
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-panel);
    background: var(--surface-raised);
  }

  .head {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-2) var(--space-4);
    padding: var(--space-3) var(--space-4);
  }

  .head.failed {
    background: var(--status-down-wash);
  }

  .words,
  .way {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .words:first-child {
    grid-column: 1 / -1;
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
    text-wrap: pretty;
  }

  .reason {
    color: var(--text);
  }

  /* The gaps show the line colour, so the tiles need no borders of their own when they wrap. */
  .tiles {
    display: grid;
    grid-template-columns: repeat(var(--tiles), minmax(0, 1fr));
    gap: var(--border-thin);
    border-block: var(--border-thin) solid var(--border-subtle);
    background: var(--border-subtle);
  }

  .fresh {
    color: var(--status-up-text);
    font-weight: var(--weight-medium);
  }

  .foot {
    display: grid;
    padding: var(--space-1) var(--space-4);
  }

  /* Both start in one cell: what the disclosure opens then has the whole width, under the button. */
  .foot > :global(*) {
    grid-area: 1 / 1;
  }

  .leave {
    display: flex;
    align-items: center;
    align-self: start;
    justify-self: end;
    min-block-size: var(--space-10);
  }

  .ways {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 17rem), 1fr));
    gap: var(--space-5) var(--space-8);
  }

  .way {
    gap: var(--space-3);
    font-size: var(--text-sm);
  }

  /* The last button of each way stands on one line with the other's. */
  .way > :global(button:last-child) {
    margin-block-start: auto;
  }

  @container (inline-size < 34rem) {
    .head {
      grid-template-columns: minmax(0, 1fr);
      justify-items: start;
    }

    .tiles {
      grid-template-columns: repeat(var(--narrow), minmax(0, 1fr));
    }

    /* The Code tools take a row of their own. */
    .tiles > :global(:nth-child(3)) {
      grid-column: 1 / -1;
    }
  }

  @container (inline-size < 19rem) {
    .tiles {
      grid-template-columns: minmax(0, 1fr);
    }

    .foot > .leave {
      grid-area: 2 / 1;
      justify-self: start;
    }
  }
</style>
