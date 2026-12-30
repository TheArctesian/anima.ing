<script lang="ts">
  import { tick } from 'svelte';
  import { adoptionMessage, useCommandLineAdoption } from '$lib/desktop/command-line/adoption.svelte';
  import { press } from '$lib/motion/roles/press';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { canRemove, describeCommandLine, installTarget, profileAdvice } from './command-line';
  import { CommandLineTool, desktopCommandLineShell, type CommandLineShell } from './command-line.svelte';

  const { shell = desktopCommandLineShell }: { shell?: CommandLineShell } = $props();

  // The row keeps the shell it was mounted with.
  // svelte-ignore state_referenced_locally
  const tool = new CommandLineTool(shell);
  let confirmButton = $state<HTMLButtonElement | null>(null);
  let installButton = $state<HTMLButtonElement | null>(null);

  $effect(() => {
    void tool.load();
  });

  const adoption = useCommandLineAdoption();
  const windows = /Windows NT/.test(navigator.userAgent);

  const target = $derived(installTarget(tool.status));
  const showStatus = $derived(tool.status !== null || tool.problem === null);
  const advice = $derived(profileAdvice(tool.status));

  async function ask(): Promise<void> {
    tool.askInstall();
    await tick();
    confirmButton?.focus();
  }

  async function cancel(): Promise<void> {
    tool.cancel();
    await tick();
    installButton?.focus();
  }
</script>

<SettingRow label="Command line tool">
  {#snippet hint()}
    <p class="hint state" aria-live="polite">
      {#if tool.confirming !== null}
        {#if windows}Add <strong>{tool.confirming.folder}</strong> to your user PATH?
        {:else}Install anima at <strong>{tool.confirming.path}</strong>?{/if}
      {:else}
        {#if showStatus}{describeCommandLine(tool.status)}{/if}
        {#if adoption !== undefined}
          {#if showStatus}<br />{/if}
          {adoptionMessage[adoption.phase]}
        {/if}
      {/if}
    </p>
    {#if windows}
      <p class="hint">Install adds the bundled command line tool to your user PATH. Open a new terminal afterward. Remove takes its folder off PATH; the bundled program stays.</p>
    {/if}
    {#if advice !== null && tool.confirming === null}
      <p class="hint">
        {advice.folder} is not on the login shell PATH. If a new terminal does not find anima, add this to your shell
        profile: <code>{advice.line}</code>
      </p>
    {/if}
  {/snippet}
  {#if tool.confirming !== null}
    <button type="button" bind:this={confirmButton} disabled={tool.busy} onclick={() => void tool.confirm()} {@attach press()}>
      Confirm
    </button>
    <button type="button" onclick={() => void cancel()} {@attach press()}>Cancel</button>
  {:else}
    {#if adoption?.phase === 'failed'}
      <button type="button" onclick={() => { adoption.retry += 1; }} {@attach press()}>
        Retry sign-in
      </button>
    {/if}
    <button type="button" bind:this={installButton} disabled={target === null || tool.busy} onclick={() => void ask()} {@attach press()}>
      Install
    </button>
    <button type="button" disabled={!canRemove(tool.status) || tool.busy} onclick={() => void tool.remove()} {@attach press()}>
      Remove
    </button>
  {/if}
  {#snippet message()}
    <p role="alert">{tool.problem ?? ''}</p>
  {/snippet}
</SettingRow>

<style>
  /* Two lines are reserved, so a long path does not move the rows below it (MOT-007). */
  .state {
    min-block-size: calc(2 * var(--text-sm) * var(--leading-tight));
    overflow-wrap: anywhere;
  }

  code {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }

  button {
    box-sizing: border-box;
    block-size: var(--space-8);
    padding: 0 var(--space-4);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    font-size: var(--text-md);
    white-space: nowrap;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  button:hover:enabled {
    background: var(--surface-hover);
  }

  button:disabled {
    color: var(--text-secondary);
    opacity: var(--opacity-disabled);
    cursor: not-allowed;
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
