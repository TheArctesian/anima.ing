<script lang="ts">
  import { onDestroy } from 'svelte';
  import { resolve } from '$app/paths';
  import { installLocalHub, readLocalAccount, readLocalHub, stopLocalHub, type LocalHubStatus } from '$lib/desktop/local-hub/shell';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { isMac } from '$lib/platform/mac';
  import { linkText, pollUntilSettled, progressOf, stateText } from '$lib/local-hub/state';

  interface Props {
    /** The hub is ready; `accountExists` when an operator account is already there (FRN-002). */
    onready: (accountExists: boolean) => void;
    /** Waits between reads; tests pass their own (CQ-021). */
    wait?: (ms: number) => Promise<void>;
  }

  const { onready, wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms)) }: Props = $props();
  const mac = isMac(navigator.userAgent);
  let status = $state<LocalHubStatus | null>(null);
  let problem = $state<string | null>(null);
  let working = $state(false);
  /** Nothing runs until the operator asks: opening the page installs nothing. */
  let started = $state(false);
  let stopped = $state(false);
  let gone = false;

  onDestroy(() => {
    gone = true;
  });

  async function install(): Promise<void> {
    gone = false;
    started = true;
    stopped = false;
    working = true;
    problem = null;
    const before = await readLocalHub();
    const ready = before.ok && before.value.installed && progressOf(before.value) === 'ready';
    if (!ready) {
      const installed = await installLocalHub();
      if (!installed.ok) return stop(installed.message);
    }
    if (gone) return;
    const last = await pollUntilSettled({ read: readLocalHub, wait, seen: (seen) => (status = seen), stopped: () => gone });
    if (last === null) return;
    if (!last.ok) return stop(last.message);
    if (progressOf(last.value) !== 'ready') return stop(null);
    const account = await readLocalAccount();
    if (!account.ok) return stop(account.message);
    onready(account.value !== null);
  }

  function stop(message: string | null): void {
    working = false;
    problem = message;
  }

  /** Stops waiting and stops the hub that was starting, so nothing keeps running behind the page. */
  async function cancel(): Promise<void> {
    gone = true;
    working = false;
    status = null;
    const result = await stopLocalHub();
    stopped = result.ok;
    problem = result.ok ? null : result.message;
  }
</script>

<!-- The state line says "The first start can take a few minutes." while the hub starts, so this line does not. -->
<p>Installs and starts the hub, its database, gateway and link on this computer. It keeps running in the background.</p>
<div class="state" role="status" aria-live="polite">
  {#if status !== null}
    <p>{stateText(status, mac)}</p>
    {#if linkText(status) !== null}<p class="link">{linkText(status)}</p>{/if}
  {:else if working}
    <p>Installing.</p>
  {:else if stopped}
    <p>Stopped. The hub is not running.</p>
  {/if}
</div>
<p class="problem" role="alert">{problem ?? ''}</p>
<div class="actions">
  {#if working}
    <FormButton tone="ghost" onclick={() => void cancel()}>Cancel</FormButton>
  {:else}
    <a class="back" href={resolve('/welcome')}>Back</a>
    <FormButton tone="primary" onclick={() => void install()}>{started ? 'Try again' : 'Install and start'}</FormButton>
  {/if}
</div>

<style>
  p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  /* Room for the longest state (two lines) and the link's line, so the lines below do not move as it changes (MOT-007). */
  .state {
    display: grid;
    gap: var(--space-1);
    align-content: start;
    min-block-size: calc(3 * var(--text-md) * var(--leading-normal) + var(--space-1));
  }

  .actions {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .back {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .problem {
    min-block-size: calc(var(--text-md) * var(--leading-normal));
  }

  .link {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .problem:not(:empty) {
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-down);
  }
</style>
