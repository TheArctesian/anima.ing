<script lang="ts">
  import { setAutomatic } from '$lib/devices/enrollment/automatic';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import type { ThisComputerShell } from '$lib/desktop/daemon/shell';
  import Field from '$lib/devices/form/form/Field.svelte';
  import { contextHubIsHosted } from '$lib/hosted/context';
  import ProviderTools from './tools/ProviderTools.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import type { MetricsSource } from '$lib/hub/generated/graphql';
  import { flip, measure, type Places } from '$lib/motion/roles/flip';
  import { fade } from '$lib/motion/roles/transitions';
  import SectionLabel from '$lib/page/SectionLabel.svelte';
  import { installCommand, refusalMessage } from './command';
  import { clockText } from './countdown';
  import { DaemonInstall, type DaemonCalls, type ClipboardSink } from './install.svelte';
  import { revokeWarning } from './revoke';
  import { DAEMON_TARGETS, BUILT_RELEASE, targetOfPlatform, type DaemonRelease, type DaemonTarget } from './release';
  import { ThisComputerInstall } from './this-computer.svelte';
  import ThisComputerButton from './ThisComputerButton.svelte';
  import InstalledDaemon from './installed/InstalledDaemon.svelte';

  interface Props {
    deviceId: string;
    deviceName: string;
    /** The device's host: when it is this computer's VPN address, the desktop app can install here (R-060). */
    host: string;
    /** The device's saved source: DAEMON shows the installed state. */
    source: MetricsSource;
    calls: DaemonCalls;
    /** The hub's origin, as the daemon must reach it. */
    origin: string;
    now: () => Date;
    release?: DaemonRelease | null;
    clipboard?: ClipboardSink;
    /** Runs `run` after `milliseconds`; returns the function that cancels it. */
    later?: (run: () => void, milliseconds: number) => () => void;
    /** True when the page was opened at `#daemon`: the panel's heading takes focus. */
    reveal?: boolean;
    /** The desktop shell's calls; `null` in a browser, where only the install command is shown. */
    shell?: ThisComputerShell | null;
  }

  const {
    deviceId,
    deviceName,
    host,
    source,
    calls,
    origin,
    now,
    release = BUILT_RELEASE,
    clipboard = navigator.clipboard,
    later = (run, milliseconds) => {
      const timer = setTimeout(run, milliseconds);
      return () => { clearTimeout(timer); };
    },
    reveal = false,
    shell = null,
  }: Props = $props();

  // The device, hub and clock are fixed for the life of the panel.
  // svelte-ignore state_referenced_locally
  const install = new DaemonInstall(calls, deviceId, { now, clipboard, later });
  // svelte-ignore state_referenced_locally
  const here = new ThisComputerInstall(calls, shell, { id: deviceId, host }, origin);
  // The release is fixed for the life of the panel.
  // svelte-ignore state_referenced_locally
  let target = $state<DaemonTarget | null>(release === null ? null : targetOfPlatform(navigator.platform, navigator.userAgent));
  /** A hub that Anima.ing hosts has no VPN, so the revoke warning names none (R-222). */
  const hosted = contextHubIsHosted();
  let confirming = $state(false);
  let local = $state(false);
  /** Each opening of the revoke dialog is a new dialog, so one that finished does not stay finished. */
  let opening = $state(0);
  let section = $state<HTMLElement>();
  const heading = (): HTMLElement | null | undefined => section?.querySelector<HTMLElement>('#daemon-heading');
  /** The line with the label and the code: focused when the code opens, so both are read out. */
  let codeLine = $state<HTMLElement>();
  let remoteCode = $state(true);
  let byHand = $state(false);
  const result = $derived(install.code === null ? null : installCommand({ release, target, remoteCode, code: install.code, origin }));
  const commandText = $derived(result?.ok === true ? result.command.text : null);
  // A read after Close or expiry can show that the code was used: the device is then an DAEMON device.
  const isDaemon = $derived(source === 'DAEMON' || install.status?.metricsSource === 'DAEMON');
  const view = $derived(install.code !== null ? 'code' : isDaemon ? 'daemon' : 'idle');
  const copyShown = $derived(install.copied !== null && install.copied.text === commandText ? install.copied : null);
  /** Everything that changes the panel's height; each change moves what lies below by FLIP (MOT-002, 5.7.3 Disclosure, MOT-006). */
  const layout = $derived(
    [view, copyShown?.count ?? 'no-copy', install.error?.message ?? '', install.expired, install.revoked, install.status?.metricsStale ?? 'unread', install.waiting, install.status?.daemonVersion ?? 'no-version', here.older?.why ?? 'none', install.statusError !== null, result?.ok ?? 'no-command', target ?? 'no-target', here.offered, here.error ?? ''].join('|'),
  );

  // What lies below the panel moves by FLIP when the panel changes its height.
  let below: Places | null = null;
  $effect.pre(() => {
    void layout;
    below = measure([...followers()]);
  });
  /** The view that the page opened with moved no focus, so it takes none. */
  let previous = untrack(() => view);
  $effect(() => {
    void layout;
    const shown = view;
    if (below !== null) flip(below, { spring: 'default' });
    below = null;
    void tick().then(() => { moveFocus(previous, shown); previous = shown; });
  });

  function* followers(): Generator<HTMLElement> {
    for (let next = section?.nextElementSibling; next; next = next.nextElementSibling) {
      if (next instanceof HTMLElement) yield next;
    }
  }

  /**
   * Focus follows the view (WCAG 2.4.3): to the code when it opens; to the new view's start button when the code goes, or
   * when the view that held focus went (a read after Close or expiry shows the code was used); to the heading when the view
   * has no start button.
   */
  function moveFocus(from: string, to: string): void {
    const gone = document.activeElement === document.body || document.activeElement === null;
    if (from === to || !(gone || section?.contains(document.activeElement) === true)) return;
    if (to === 'code') codeLine?.focus();
    else if (from === 'code' || gone) (start() ?? heading())?.focus();
  }

  function start(): HTMLElement | null {
    const button = section?.querySelector<HTMLElement>('[data-daemon-start]') ?? null;
    return button?.closest('[hidden]') ? null : button;
  }

  /** The repair button of a stopped daemon goes with the repair, so focus moves on when it was there (WCAG 2.4.3). */
  async function repaired(): Promise<void> {
    install.installedHere();
    await tick();
    if (document.activeElement === document.body || document.activeElement === null) heading()?.focus();
  }

  onMount(() => {
    if (source === 'DAEMON') void install.loadStatus();
    void here.check();
    if (reveal) heading()?.focus();
  });
  onDestroy(() => { here.dispose(); });
  // The first readings after an install and each later silence change the state on the open page (MET-018, MET-024).
  $effect(() => isDaemon ? install.follow() : undefined);
  const stale = $derived(install.status?.metricsStale);
  $effect(() => {
    // Read again when the metrics stop or come back: the app can repair the daemon by itself meanwhile (HMD-055).
    void stale;
    if (here.offered && isDaemon) void here.readOlder();
  });
  $effect(() => {
    if (install.code === null) return;
    const timer = setInterval(() => { install.tick(); }, 1000);
    return () => { clearInterval(timer); };
  });
</script>

{#snippet codeChoice()}
    <label><input type="checkbox" bind:checked={remoteCode} /> Allow supervised remote Code starts</label>
    <p class="state">{here.offered && isDaemon
      ? 'Only for a first install. Your sharing choices stay.'
      : 'On a new personal installation, share conversations only in ~/Anima-Workspaces. Linux requires the protected Code service. Existing sharing choices stay unchanged.'}</p>
{/snippet}

{#snippet starter(label: string)}
  {#if install.expired}
    <p role="status">Code expired. Make a new one.</p>
  {/if}
  {#if install.error !== null}
    <p role="alert">{install.error.message}</p>
  {/if}
  {@render codeChoice()}
  {#if here.offered && !isDaemon}
    {#if remoteCode}
      <ThisComputerButton install={here} onInstalled={() => void repaired()} />
    {:else}
      <p class="state">Use the install command to leave remote Code starts off.</p>
    {/if}
  {/if}
  <!-- On this computer the command stays as the way round a failed install, and for an install by hand. -->
  <FormButton data-daemon-start onclick={() => void install.makeCode()} aria-disabled={install.busy} aria-busy={install.busy}>
    {install.busy ? 'Making code…' : here.offered ? 'Show install command' : label}
  </FormButton>
{/snippet}

{#snippet tools()}<ProviderTools owns={() => shell?.ownsHost(host) ?? Promise.resolve(false)} />{/snippet}
{#snippet reinstall()}{@render starter('Reinstall daemon')}{/snippet}

{#snippet code(shown: string)}
  <p tabindex="-1" bind:this={codeLine}>
    <span>Enrolment code</span>
    <code class="code">{shown}</code>
  </p>
  <p class="state timer" role="timer" aria-live="off">Works once and expires in {clockText(install.left)}.</p>
  {#if release !== null}
    <Field label="Computer" field="daemon-target" errors={[]}>
      {#snippet control(attributes)}
        <select {...attributes} bind:value={target}>
          {#if target === null}<option value={null} disabled>Choose</option>{/if}
          {#each DAEMON_TARGETS as choice (choice.target)}
            <option value={choice.target}>{choice.label}</option>
          {/each}
        </select>
      {/snippet}
    </Field>
  {/if}
  {#if result?.ok === true}
    {@render codeChoice()}
    <pre class="command" aria-label="Install command">{result.command.text}</pre>
    {#if result.command.kind === 'enrol-only'}<p>{result.command.note}</p>{/if}
    <FormButton onclick={() => void install.copy(result.command.text)}>Copy command</FormButton>
    {#if copyShown !== null}
      {#key copyShown.count}
        <p role="status">{copyShown.ok ? 'Copied.' : 'Copy failed. Select the command and copy it.'}</p>
      {/key}
    {/if}
  {:else if result?.ok === false}
    <p role="alert">{refusalMessage(result.refusal)}</p>
  {/if}
  <FormButton onclick={() => { install.close(); }}>Close</FormButton>
{/snippet}

<section class="daemon" id="daemon" aria-labelledby="daemon-heading" bind:this={section}>
  <SectionLabel text="Daemon" icon="carbon:chip" level={3} id="daemon-heading" focusable />
  <!-- One-sided on purpose: the outgoing view holds the code and the focused button, so it leaves the document at once (LOG-007, WCAG 2.4.3); the incoming one fades in. -->
  {#key view}
    <div class="body" in:fade>
      {#if view === 'code' && install.code !== null}
        {@render code(install.code)}
      {:else if view === 'daemon'}
        <InstalledDaemon
          {deviceName}
          {install}
          {here}
          bind:byHand
          tools={here.offered && shell ? tools : undefined}
          command={reinstall}
          onRepaired={() => void repaired()}
          onLeave={() => { local = here.offered; opening += 1; confirming = true; }}
        />
      {:else}
        <p>Install the daemon on {deviceName} to send metrics.</p>
        {@render starter('Install daemon')}
      {/if}
    </div>
  {/key}
</section>

{#key opening}
  <ConfirmModal
    open={confirming}
    title={local ? 'Unenroll this computer?' : 'Revoke the daemon on ' + deviceName + '?'}
    body={revokeWarning(hosted)}
    lines={local ? ['This turns off automatic enrollment for this hub and revokes the daemon’s access. Your files and device record stay in place.'] : []}
    confirmLabel={local ? 'Unenroll' : 'Revoke daemon'}
    onConfirm={async () => {
      if (local) {
        if (!await shell?.ownsHost(host).catch(() => false)) {
          return { ok: false, error: { code: 'CONFLICT', message: 'The computer changed. Refresh Devices and check the name.' } };
        }
        try { await setAutomatic(origin, false); }
        catch { return { ok: false, error: { code: 'CONFLICT', message: 'Could not save your choice. Check device storage.' } }; }
      }
      const done = await install.revoke();
      if (done.ok) {
        confirming = false;
        // A revoked daemon works again only after a new install.
        byHand = true;
      }
      else if (local) return { ok: false, error: { code: 'UNAVAILABLE', message: 'Automatic enrollment is off. Revocation was not confirmed. Reconnect and try again.' } };
      return done;
    }}
    onCancel={() => { confirming = false; }}
  />
{/key}

<style>
  .daemon {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding-block-start: var(--space-6);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
  }

  .state {
    font-size: var(--text-sm);
  }

  .code,
  .command {
    font-family: var(--font-mono);
    user-select: all;
  }

  .code {
    overflow-wrap: anywhere;
  }

  .timer {
    font-variant-numeric: tabular-nums;
  }

  p[tabindex]:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  .command {
    box-sizing: border-box;
    inline-size: 100%;
    margin: 0;
    padding: var(--space-3);
    overflow-x: auto;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    background: var(--surface-overlay);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    color: var(--text);
    font-size: var(--text-sm);
  }

  .body {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    inline-size: 100%;
  }
</style>
