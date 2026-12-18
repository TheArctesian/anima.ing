<script lang="ts">
  import StorageSection from '$lib/metrics/storage/StorageSection.svelte';
  import { isHubDevice } from '$lib/devices/actions/actions';
  import { hasMetrics } from '$lib/metrics/source/has-metrics';
  import { untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import type { DeviceDetail } from '$lib/devices/api';
  import LiveNotice from '$lib/hub/notice/LiveNotice.svelte';
  import LogList from '$lib/events/panel/LogList.svelte';
  import type { CheckFormValues } from '$lib/checks/form/model/values';
  import { containersApi } from '$lib/containers/api';
  import ContainersPanel from '$lib/containers/ContainersPanel.svelte';
  import { StorageStore } from '$lib/containers/storage/storage.svelte';
  import { hostingApi } from '$lib/hosting/api';
  import { HostingStore } from '$lib/hosting/store.svelte';
  import { thisComputerShell } from '$lib/desktop/daemon/shell';
  import { screenSharingCalls } from '$lib/devices/screen-sharing/calls';
  import { readiness } from '$lib/code/mobile/setup/readiness';
  import { osUpdatesApi } from '$lib/os-updates/api';
  import { machineWorkApi } from '$lib/devices/work/api';
  import { readKept } from '$lib/hosted/kept/api';
  import { metricsApi } from '$lib/metrics/api';
  import { useHub } from '$lib/hub/context';
  import { press } from '$lib/motion/roles/press';
  import { useSessions } from '$lib/sessions/sessions.svelte';
  import { openWebInterface } from '$lib/web-interfaces/open/open';
  import { webViewShell } from '$lib/web-interfaces/shell/client-shell';
  import { vpnApi } from '$lib/vpn/api';
  import { VpnLive } from '$lib/vpn/live.svelte';
  import type { SessionProtocol } from '$lib/sessions/tabs';
  import ChecksPanel from '../checks/ChecksPanel.svelte';
  import type { DeviceId } from '../device-id';
  import { Detail } from '../detail.svelte';
  import DeviceBar from '../header/DeviceBar.svelte';
  import OverviewLocation from '$lib/devices/atlas/location/evidence/OverviewLocation.svelte';
  import OverviewPanel from '../overview/OverviewPanel.svelte';
  import OverviewSkeleton from '../overview/OverviewSkeleton.svelte';
  import SessionsPanel from '../sessions/SessionsPanel.svelte';
  import SettingsPanel from '../settings/SettingsPanel.svelte';
  import TabPanel from '../tabs/TabPanel.svelte';
  import Tabs from '$lib/tabs/Tabs.svelte';
  import { TAB_ITEMS, isTab, placeSearch, readPlace, type SettingsSection, type TabPlace } from '../tabs/tabs';
  import { phoneLayout } from '$lib/nav/phone/layout.svelte';
  import { responseText } from '../phone/phone';
  import PhoneChecks from '../phone/PhoneChecks.svelte';
  import PhoneDeviceTabs from '../tabs/PhoneDeviceTabs.svelte';
  import HeartbeatBar from '$lib/checks/HeartbeatBar.svelte';
  import PhoneConnect from '../phone/PhoneConnect.svelte';
  import PhoneHead from '../phone/PhoneHead.svelte';
  import PhoneHeadWaiting from '../phone/PhoneHeadWaiting.svelte';
  import '../phone/device.css';
  import { detailCalls } from './calls';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import DeviceMissing from './DeviceMissing.svelte';

  /** The device's ID, parsed at the route edge; the route mounts this only for a well-formed one (D-14). */
  const { id }: { id: DeviceId } = $props();

  // The panels take data and callbacks; `Detail` and `detailCalls` reach the hub (D-1).
  const hub = useHub();
  const osUpdates = osUpdatesApi(hub);
  const work = machineWorkApi(hub);
  const sessions = useSessions();
  const screenSharing = { calls: screenSharingCalls(hub), onEnabled: (next: DeviceDetail) => { detail.setDevice(next); } };
  const now = () => new Date();
  const daemonCalls = metricsApi(hub);
  const daemonShell = thisComputerShell(hub);
  const daemon = $derived({ calls: daemonCalls, origin: hub.address.origin, reveal: page.url.hash === '#daemon', shell: daemonShell });
  // The layout mounts a new page for each path, so the ID never changes under this one.
  // svelte-ignore state_referenced_locally
  const detail = new Detail(hub, id, now);
  const { metrics, sessionPages, feed } = detail;

  const calls = detailCalls(hub, detail, () => void goto(resolve('/devices')));
  const place = $derived(readPlace(page.url.searchParams));
  const device = $derived(detail.device);
  const loading = $derived(device === null && detail.error === null && !detail.missing);
  const checksLoading = $derived(detail.checks === null && detail.checksError === null);
  const metricsSource = $derived(device?.metricsSource ?? null);
  const phone = $derived(phoneLayout());

  // One VPN subscription for the page; the Overview card reads this device's node from it (VPN-005).
  const vpnLive = new VpnLive(vpnApi(hub));
  const vpn = $derived(vpnLive.picture?.nodes.find((node) => node.device?.id === device?.id) ?? null);

  $effect(() => {
    void vpnLive.load();
    return () => {
      vpnLive.stop();
    };
  });

  $effect(() => {
    detail.start();
    return () => {
      detail.stop();
    };
  });

  $effect(() => {
    detail.showTab(place.tab);
  });

  // HSE-008: the tab shows the one list of Hosting narrowed to this machine. The hub reads the containers when the tab
  // opens, and again only when the operator asks; the images and the networks when one is first opened.
  // svelte-ignore state_referenced_locally
  const storage = new StorageStore(containersApi(hub, id));
  const containers = new HostingStore(hostingApi(hub));
  const containersReady = $derived(place.tab === 'containers' && device !== null);
  $effect(() => {
    if (!containersReady) return;
    untrack(() => {
      if (device === null) return;
      containers.only = { id: device.id, name: device.name, state: device.status };
      void containers.load();
    });
  });

  // The bar says why a device is not up from its checks (D16), so they load on every tab while it is not.
  $effect(() => {
    if (device !== null && device.status !== 'UP') untrack(() => void detail.loadChecks());
  });

  $effect(() => {
    detail.showMetrics(place.tab, place.range);
  });

  // The phone Overview shows heartbeat history in Health details.
  $effect(() => {
    if (phone && device !== null && place.tab === 'overview') untrack(() => void detail.loadBeats());
  });

  /** D-9: the tab and section go to the URL, so Back and a reload restore them. */
  function go(next: TabPlace): void {
    // eslint-disable-next-line svelte/no-navigation-without-resolve -- the path comes from resolve(); only the query is added
    void goto(`${resolve('/devices')}/${encodeURIComponent(id)}${placeSearch(next)}`, { keepFocus: true, noScroll: true });
  }

  /** The Overview's way to the Daemon panel on the Settings tab; the panel takes focus (MET-019). */
  function daemonPanel(): void {
    // eslint-disable-next-line svelte/no-navigation-without-resolve -- the path comes from resolve(); only the query and hash are added
    void goto(`${resolve('/devices')}/${encodeURIComponent(id)}${placeSearch({ tab: 'settings', section: null, range: 'HOUR' })}#daemon`, { keepFocus: true, noScroll: true });
  }

  function selectDeviceTab(tab: string): void {
    if (isTab(tab)) go({ tab, section: null, range: 'HOUR' });
  }

  function settings(section: SettingsSection | null): void {
    go({ tab: 'settings', section, range: 'HOUR' });
  }

  /** Opens a tab for the protocol of the header button that grows from it (RA-030, MOT-005). */
  function connect(protocol: SessionProtocol, button: HTMLElement): void {
    if (device === null) return;
    sessions.openSession({ deviceId: device.id, deviceName: device.name, os: device.os, ...(device.distribution == null ? {} : { distribution: device.distribution }), protocol, origin: button.getBoundingClientRect() });
  }

  /** Opens the interface as its setting says: a web tab that grows from the button, or the system browser (WEB-003, WEB-011). */
  function openWeb(webInterface: DeviceDetail['webInterfaces'][number], button: HTMLElement): void {
    if (device === null) return;
    void openWebInterface(sessions, webViewShell(), { device, webInterface, origin: button.getBoundingClientRect() });
  }
</script>

{#snippet checksFailure(message: string)}
  <div class="notice" role="alert">
    <p>{message}</p>
    <button tabindex="0" type="button" onclick={() => void detail.loadChecks()} {@attach press()}>Retry</button>
  </div>
{/snippet}

{#snippet deviceTabs()}
  <Tabs items={TAB_ITEMS} selected={place.tab} label="Device" idPrefix="device" onSelect={selectDeviceTab} />
{/snippet}

{#snippet phoneChecks()}
  <p>Response · {responseText(detail.beats ?? [])}</p>
  <HeartbeatBar beats={detail.beats ?? []} />
  <PhoneChecks checks={detail.checks ?? []} />
{/snippet}

{#snippet overviewChecksNotice()}
  {#if detail.checksError !== null}{@render checksFailure(detail.checksError.message)}{/if}
{/snippet}

{#snippet overviewSkeleton()}
  <OverviewSkeleton range={place.range} source={metricsSource ?? 'NONE'} {now} />
{/snippet}

<section class="detail">
  {#if phone && device !== null}
    <PhoneHead {device} checks={detail.checks} overview={place.tab === 'overview'} onSettings={() => { settings(null); }}>
      {#snippet actions()}<PhoneConnect {device} onConnect={connect} onSettings={settings} />{/snippet}
    </PhoneHead>
    <div class="phone-device-tabs"><PhoneDeviceTabs selected={place.tab} onSelect={selectDeviceTab} /></div>
  {:else if phone && loading}
    <PhoneHeadWaiting />
    <div class="phone-device-tabs"><PhoneDeviceTabs selected={place.tab} onSelect={selectDeviceTab} /></div>
  {:else}
    <DeviceBar {device} checks={detail.checks} onConnect={connect} onOpenWeb={openWeb} {screenSharing} onSettings={settings} tabs={device !== null || loading ? deviceTabs : undefined} />
  {/if}
  {#if page.state.credentialError !== undefined}
    <p class="notice" role="alert">
      Device added, credential not stored: {page.state.credentialError} Enter it again in Settings.
    </p>
  {/if}
  {#if detail.missing}
    <DeviceMissing />
  {:else if detail.error !== null}
    <ErrorState message={`The device did not load. ${detail.error.message}`} onRetry={() => void detail.load()} />
  {:else}
    <!-- D-9: while the device loads, the open tab's panel is busy and shows its skeleton under the tabs; one panel for
         each tab, so the skeleton cross-fades into the content (MOT-007). -->
    {#if device !== null}<LiveNotice message={detail.liveError?.message ?? null} gap="end" />{/if}
    {#if place.tab === 'overview'}
      <TabPanel name="overview" {loading} skeleton={overviewSkeleton}>
        {#if device !== null}
          {#snippet location()}<OverviewLocation device={id} />{/snippet}
          <OverviewPanel
            {location}
            {device}
            checks={detail.checks ?? []}
            checksPending={checksLoading}
            checksNotice={detail.checksError === null ? undefined : overviewChecksNotice}
            onStorage={() => selectDeviceTab('storage')}
            onReviewChecks={() => selectDeviceTab('checks')}
            {metrics}
            range={place.range}
            {vpn}
            {now}
            onRange={(range) => { go({ tab: 'overview', section: null, range }); }}
            onRetry={() => void metrics.load(place.range, device.metricsSource)}
            onSettings={daemonPanel}
            onConnect={phone ? undefined : connect}
            onOpenWeb={openWeb}
            onSection={settings}
            readKept={() => readKept(hub)}
            {work}
            readCode={['MACOS', 'LINUX', 'WINDOWS'].includes(device.os ?? '') ? () => readiness(hub, id, device.os === 'LINUX') : undefined}
            osUpdates={device.os === 'LINUX' && device.host.toLowerCase().startsWith('fd41:4e49:4d41:') ? osUpdates : undefined}
            checksSummary={phone ? phoneChecks : undefined}
          />
        {/if}
      </TabPanel>
    {:else if place.tab === 'storage'}
      <TabPanel name="storage" {loading}>
        {#if device}
          {#if isHubDevice(device)}
            <p>Hub data usage is available under Plan and usage in Overview.</p>
          {:else if !hasMetrics(device.metricsSource)}
            <p>Storage requires device metrics.</p>
            <button tabindex="0" type="button" onclick={daemonPanel}>Open Settings</button>
          {:else}
            {#if device.metricsStale}<p role="status">Showing the last reported storage reading.</p>{/if}
            <StorageSection source={device.metricsSource} drives={metrics.view?.drives ?? null} error={metrics.error} deviceId={device.id} at={metrics.readings?.at} />
            {#if metrics.error}<button tabindex="0" type="button" onclick={() => void metrics.load(place.range, device.metricsSource)}>Retry</button>{/if}
          {/if}
        {/if}
      </TabPanel>
    {:else if place.tab === 'checks'}
      <TabPanel name="checks" loading={loading || checksLoading}>
        {#if detail.checksError !== null}
          {@render checksFailure(detail.checksError.message)}
        {:else}
          <ChecksPanel
            checks={detail.checks ?? []}
            history={detail.history}
            {now}
            onHistory={(id) => { detail.openHistory(id); }}
            onCloseHistory={() => { detail.closeHistory(); }}
            onPause={(check, paused) => detail.pauseCheck(check, paused)}
            onSave={(check, values: CheckFormValues) => detail.saveCheckValues(check, values)}
            onDelete={(check) => detail.deleteCheck(check)}
          />
        {/if}
      </TabPanel>
    {:else if place.tab === 'containers'}
      <!-- The panel shows its own errors and Retry. -->
      <TabPanel name="containers" loading={loading || containers.status === 'idle' || (containers.status === 'loading' && containers.places.length === 0)}>
        <ContainersPanel hosting={containers} {storage} />
      </TabPanel>
    {:else if place.tab === 'sessions'}
      <TabPanel name="sessions" loading={loading || sessionPages.items === null && sessionPages.error === null}>
        {#if sessionPages.error !== null}
          <div class="notice" role="alert">
            <p>{sessionPages.error.message}</p>
            <button tabindex="0" type="button" onclick={() => void sessionPages.load()} {@attach press()}>Retry</button>
          </div>
        {:else}
          <SessionsPanel pages={sessionPages} {now} />
        {/if}
      </TabPanel>
    {:else if place.tab === 'logs'}
      <!-- The log list shows its own errors and Retry. -->
      <TabPanel name="logs" loading={loading || feed.log === null && feed.error === null}>
        <LogList {feed} {now} />
      </TabPanel>
    {:else}
      <TabPanel name="settings" {loading}>
        {#if device !== null}<SettingsPanel
          {device}
          section={place.section}
          calls={calls.settings}
          {daemon}
          {now}
          onTest={calls.onTest}
          onOpenChecks={() => { go({ tab: 'checks', section: null, range: 'HOUR' }); }}
          onDelete={calls.onDelete}
        />{/if}
      </TabPanel>
    {/if}
  {/if}
</section>

<style>
  .detail {
    min-inline-size: 0;
  }

  .notice {
    margin: 0 0 var(--space-4);
    color: var(--text);
  }

  .notice p {
    margin: 0 0 var(--space-2);
  }

  button {
    box-sizing: border-box;
    min-block-size: var(--target-min-desktop);
    padding: 0 var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    color: var(--text);
    font: inherit;
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
