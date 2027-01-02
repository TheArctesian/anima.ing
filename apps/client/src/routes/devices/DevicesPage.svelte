<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { untrack } from 'svelte';
  import { usePage } from '$lib/page/workspace/context';
  import { watchInventory } from '$lib/devices/workspace/inventory';
  import { readThisMachine } from '$lib/desktop/this-machine';
  import { readLink } from '$lib/desktop/link/shell';
  import type { CardDevice } from '$lib/devices/api';
  import { devicesApi } from '$lib/devices/client';
  import { parseListQuery, writeListQuery, type ListQuery } from '$lib/devices/query';
  import DeviceScreen from '$lib/devices/screen/DeviceScreen.svelte';
  import { readCloudDevice } from '$lib/desktop/cloud/device';
  import { cloudApi } from '$lib/devices/own-cloud/api';
  import { OwnCloudState } from '$lib/devices/own-cloud/own-cloud.svelte';
  import OwnCloud from '$lib/devices/own-cloud/OwnCloud.svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { automatic, enrollmentReady, setAutomatic, watchAutomatic } from '$lib/devices/enrollment/automatic';
  import { enrolAtAddress, type DeviceEnrolment } from '$lib/hosted/this-computer';
  import { enrolLinkedDevice } from '$lib/devices/enrollment/enrol-linked-device';
  import { enableMobileMetrics } from '$lib/metrics/mobile/report';
  import { clearPendingEnrolment, pendingEnrolment } from '$lib/devices/enrollment/pending-enrolment';
  import Choice from '$lib/devices/enrollment/Choice.svelte';
  import { VPN_SITE } from '$lib/devices/form/site';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import { carryEnrollmentCode, enrollmentCode, takeEnrollmentCode } from '$lib/link/enrollment-code';
  import AccessSetup from '$lib/link/ports/AccessSetup.svelte';
  import InviteMaker from '$lib/link/InviteMaker.svelte';
  import { commandCalls } from '$lib/link/command/api';
  import CommandMaker from '$lib/link/command/CommandMaker.svelte';
  import { createClock } from '$lib/nav/clock.svelte';
  import { isAndroid, isIPad, isMobile } from '$lib/platform/mobile';
  import { linkApi } from '$lib/link/api';
  import QrReader from '$lib/qr/QrReader.svelte';
  import { useHub } from '$lib/hub/context';
  import { screenSharingCalls } from '$lib/devices/screen-sharing/calls';
  import { wakeApi } from '$lib/sessions/wake/api';
  import { useSessions } from '$lib/sessions/sessions.svelte';
  import { openWebInterface } from '$lib/web-interfaces/open/open';
  import { webViewShell } from '$lib/web-interfaces/shell/client-shell';
  import { capabilities } from '$lib/platform/platform';
  import type { SessionProtocol } from '$lib/sessions/tabs';

  const workspace = usePage();
  const active = $derived(workspace.active);
  const sessions = useSessions();
  const hub = useHub();
  const devices = devicesApi(hub);
  const wake = wakeApi(hub);
  const screenSharing = screenSharingCalls(hub);

  const link = linkApi(hub);
  const command = commandCalls(hub);
  const cloud = new OwnCloudState(cloudApi(hub));
  const cloudConnected = $derived((cloud.accounts?.length ?? 0) > 0);
  let opening = $state<'list' | 'order' | 'import'>('list');
  const clock = createClock(1000);
  const platform = capabilities();
  const deviceName = isIPad(navigator) ? 'iPad' : isAndroid(navigator) ? 'Android device' : 'iPhone';
  const selfLabel = platform.thisMachine ? 'Enroll this computer' : `Enroll this ${deviceName}`;
  const canScan = platform.deviceLink && isMobile(navigator);
  const canEnrolHere = platform.thisMachine || platform.deviceLink;
  const inventory = { hosts: devices.hosts, sites: devices.sites, createSite: devices.createSite, createDevice: devices.create };
  let enabled = $state(automatic(hub.address.origin));
  $effect(() => watchAutomatic(hub.address.origin, (value) => { enabled = value; }));
  async function toggleEnrollment(): Promise<void> {
    try {
      await setAutomatic(hub.address.origin, !enabled);
      enabled = automatic(hub.address.origin);
    } catch { result = 'failed'; }
  }
  const android = platform.deviceLink && isAndroid(navigator);
  const currentLink = {
    ...inventory,
    link: readLink,
    linkDevices: link.devices,
    ...(platform.deviceLink && isMobile(navigator) ? { enableMetrics: (host: string) => enableMobileMetrics(hub, host) } : {}),
  };
  const tablet = deviceName === 'iPad' || (android && Math.min(screen.width, screen.height) >= 600);
  const mobileDevice = {
    name: deviceName,
    kind: tablet ? 'tablet' : 'phone',
    os: android ? 'ANDROID' : deviceName === 'iPad' ? 'IPADOS' : 'OTHER',
  } as const;
  let panel = $state<'choose' | 'invite' | 'cloud' | null>(null);
  /** How the other device enrolls: with the app, or with a command where the app is not. */
  let way = $state<'app' | 'command'>('app');
  let busy = $state(false);
  let result = $state<DeviceEnrolment | null>(null);
  let listVersion = $state(0);

  $effect(() => watchInventory(hub, () => { listVersion += 1; }));
  // A person can connect an account in Settings and come back.
  $effect(() => { if (active) untrack(() => void cloud.loadAccounts()); });
  let connected = false;
  let interrupted = false;
  $effect(() => {
    if (hub.status.current.connection === 'connected') {
      if (interrupted) untrack(() => { listVersion += 1; void cloud.loadAccounts(); });
      connected = true;
      interrupted = false;
    } else if (connected) interrupted = true;
  });

  const query = $derived(parseListQuery(workspace.url.searchParams));

  /** The query goes to the URL, so Back and Forward restore the list (D-4). */
  function changeQuery(next: ListQuery): void {
    if (!active) return;
    const search = writeListQuery(next).toString();
    // eslint-disable-next-line svelte/no-navigation-without-resolve -- the path comes from resolve(); only the query string is added
    void goto(`${resolve('/devices')}${search === '' ? '' : `?${search}`}`, {
      replaceState: true,
      keepFocus: true,
      noScroll: true,
    });
  }

  $effect(() => { if (!active) panel = null; });

  async function enrollHere(): Promise<DeviceEnrolment> {
    if (!platform.thisMachine) {
      return enrolLinkedDevice(hub.address.origin, currentLink, mobileDevice);
    }
    if (hubIsHosted(hub.address.origin)) {
      const device = await readCloudDevice();
      if (!device) return 'not-linked';
      return enrolLinkedDevice(hub.address.origin, currentLink, {
        name: device.computer.trim() || device.name, kind: 'workstation', os: device.os,
      });
    }
    const machine = await readThisMachine(hub);
    if (machine === null) return enrolLinkedDevice(hub.address.origin, currentLink, { name: 'Computer', kind: 'workstation' });
    return enrolAtAddress(inventory, VPN_SITE, {
      name: machine.name.trim() || 'Computer', host: machine.vpnAddress, kind: 'workstation', os: machine.os, tags: [],
    });
  }

  async function enroll(): Promise<void> {
    if (busy) return;
    busy = true;
    result = null;
    try {
      result = await enrollHere();
      if (platform.thisMachine && (result === 'added' || result === 'already-added')) {
        await setAutomatic(hub.address.origin, true);
        enabled = true;
      }
      if (result === 'added' || result === 'metrics-failed') listVersion += 1;
    } catch {
      result = 'failed';
    } finally {
      busy = false;
    }
  }

  function scannedInvite(text: string): boolean {
    const code = enrollmentCode(text);
    if (code === null) return false;
    carryEnrollmentCode(code);
    panel = null;
    void goto(resolve('/welcome/join')).then(takeEnrollmentCode, takeEnrollmentCode);
    return true;
  }

  function openCloud(first: typeof opening): void {
    opening = first;
    panel = 'cloud';
  }

  function close(): void {
    if (!busy) panel = null;
  }

  async function enrollInvitedDevice(invitedKey: string): Promise<void> {
    const computer = platform.thisMachine ? await readCloudDevice() : null;
    const device = platform.thisMachine
      ? { name: computer?.computer || 'Computer', kind: 'workstation', os: computer?.os }
      : mobileDevice;
    const outcome = await enrolLinkedDevice(hub.address.origin, currentLink, { ...device, invitedKey });
    if (outcome === 'added' || outcome === 'already-added' || outcome === 'metrics-failed') clearPendingEnrolment(sessionStorage);
    if (outcome === 'added' || outcome === 'metrics-failed') listVersion += 1;
    if (outcome === 'metrics-failed') result = outcome;
  }

  async function enrollAfterSignIn(): Promise<void> {
    if (!platform.deviceLink || (platform.thisMachine && !await enrollmentReady(hub.address.origin))) return;
    const invitedKey = pendingEnrolment(sessionStorage, hub.address.origin);
    if (invitedKey !== undefined) {
      await enrollInvitedDevice(invitedKey);
    } else if (platform.thisMachine && hubIsHosted(hub.address.origin) && await enrollHere() === 'added') {
      listVersion += 1;
    }
  }

  $effect(() => {
    untrack(() => void enrollAfterSignIn().catch(() => undefined));
  });

  /** Opens a tab for the protocol of the button that grows from it (WP-14 H-1, RA-030, MOT-005). */
  function connect(device: CardDevice, protocol: SessionProtocol, button: HTMLElement): void {
    sessions.openSession({
      deviceId: device.id,
      deviceName: device.name,
      os: device.os,
      ...(device.distribution == null ? {} : { distribution: device.distribution }),
      protocol,
      origin: button.getBoundingClientRect(),
    });
  }

  /** Opens the interface as its setting says: a web tab that grows from the button, or the system browser (WEB-003, WEB-011). */
  function openWeb(device: CardDevice, webInterface: CardDevice['webInterfaces'][number], button: HTMLElement): void {
    void openWebInterface(sessions, webViewShell(), { device, webInterface, origin: button.getBoundingClientRect() });
  }
</script>

{#if platform.thisMachine}<AccessSetup automatic onSaved={() => { listVersion += 1; }} />{/if}

<section>
  <DeviceScreen {active} listVersion={listVersion + (hub.status.current.copyEnds ?? 0)} {query} onQueryChange={changeQuery} onAddDevice={() => { result = null; panel = 'choose'; }} onNewServer={() => { openCloud('order'); }} {cloudConnected} onConnect={connect} onOpenWeb={openWeb} {wake} {screenSharing} />
</section>

<Modal open={panel !== null} title={panel === 'invite' ? 'Enroll another device' : panel === 'cloud' ? 'Your cloud servers' : 'Add device'} preset="md" solid={panel === 'cloud'} reflow={panel === 'cloud'} dismissible onClose={close}>
  {#if panel === 'invite'}
    <div class="choices">
      <Segmented label="How the device enrolls" options={[{ value: 'app', label: 'Anima app' }, { value: 'command', label: 'Command line' }]} bind:value={way} />
      {#if way === 'app'}
        <InviteMaker api={link} now={clock.current} />
      {:else}
        <CommandMaker calls={command} now={clock.current} onadded={() => { listVersion += 1; }} />
      {/if}
      <FormButton tone="ghost" onclick={() => (panel = 'choose')}>Back</FormButton>
    </div>
  {:else if panel === 'cloud'}
    <div class="cloud-setup">
      <OwnCloud {cloud} {opening} onleave={close} onchanged={() => { listVersion += 1; }} />
    </div>
  {:else if panel === 'choose'}
    <div class="choices" class:mobile={canScan}>
      {#if canScan}<QrReader embedded disabled={busy} label="Scan enrollment QR" onread={scannedInvite} />{/if}
      <h3>A computer that you have</h3>
      {#if canEnrolHere}
        <Choice icon="carbon:bare-metal-server" title={selfLabel} {busy} onpick={() => void enroll()} />
      {:else}
        <p>Open the Anima app on the device you want to enroll.</p>
      {/if}
      <Choice icon="carbon:add" title={canScan ? 'Create an invite' : 'Enroll another device'} detail="With an invite, a QR code or a command" blocked={busy} onpick={() => { panel = 'invite'; }} />
      {#if platform.thisMachine}
        <FormButton tone="secondary" onclick={toggleEnrollment}>{enabled ? 'Turn off automatic enrollment' : 'Turn on automatic enrollment'}</FormButton>
        {#if !enabled}<p role="status">Automatic enrollment is off. To end existing access, revoke this computer in Devices.</p>{/if}
      {/if}
      {#if result === 'added'}<p role="status">Added to Devices.</p>
      {:else if result === 'already-added'}<p role="status">This device is already in Devices.</p>
      {:else if result === 'not-linked'}<p role="alert">Connect this device to this hub before enrolling it.</p>
      {:else if result === 'metrics-failed'}<p role="alert">This device is in Devices, but reporting didn’t start. Try enrolling it again.</p>
      {:else if result === 'failed'}<p role="alert">Couldn’t enroll this device. Try again.</p>
      {/if}
      <h3>A new server</h3>
      <Choice icon="carbon:connect" title="New server in your cloud" detail="Hetzner, DigitalOcean, AWS and 5 more. You see the price first." blocked={busy} onpick={() => { openCloud('order'); }} />
      <Choice icon="carbon:download" title="Import a server" detail="One that your cloud account has already" blocked={busy} onpick={() => { openCloud('import'); }} />
      {#if cloudConnected}<Choice icon="carbon:list" title="Your cloud servers" detail="See their state and cost, or delete one" blocked={busy} onpick={() => { openCloud('list'); }} />{/if}
    </div>
  {/if}
</Modal>

<style>
  section { min-inline-size: 0; }
  .choices { display: grid; gap: var(--space-3); justify-items: start; }
  .choices.mobile { justify-items: stretch; }
  .choices h3 { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); font-weight: var(--weight-medium); }
  .choices h3:not(:first-child) { margin-block-start: var(--space-2); }
  .choices p { margin: 0; }
  @media (max-width: 767.98px) {
    .cloud-setup {
      --control-sm: var(--target-min-touch);
      --control-md: var(--target-min-touch);
    }
  }
</style>
