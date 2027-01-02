<script lang="ts">
  import { usePage } from '$lib/page/workspace/context';
  const panelPage = usePage();
  import BuilderSettings from '$lib/settings/builders/BuilderSettings.svelte';
  import ApiKeysSection from '$lib/api-keys/ApiKeysSection.svelte';
  import DefaultsSection from '$lib/checks/defaults/DefaultsSection.svelte';
  import SignOutRow from '$lib/access/SignOutRow.svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import PlanBillingRows from '$lib/hosted/usage/PlanBillingRows.svelte';
  import { appleStore } from '$lib/desktop/cloud/shell';
  import { readAccountUsage } from '$lib/hosted/usage/read';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { useHub } from '$lib/hub/context';
  import { isOnThisComputer } from '$lib/hub/hub';
  import HubRows from '$lib/hub-address/HubRows.svelte';
  import HubLinkRow from '$lib/link/HubLinkRow.svelte';
  import LinkDevicesSection from '$lib/link/LinkDevicesSection.svelte';
  import AccessSetup from '$lib/link/ports/AccessSetup.svelte';
  import { desktopLocalHubShell, LocalHubWatch } from '$lib/local-hub/local-hub.svelte';
  import LocalModels from '$lib/local-models/LocalModels.svelte';
  import LocalHubSection from '$lib/local-hub/LocalHubSection.svelte';
  import ShortcutReference from '$lib/code/settings/ShortcutReference.svelte';
  import NoticeRows from '$lib/code/settings/NoticeRows.svelte';
  import ReaderRows from '$lib/code/settings/ReaderRows.svelte';
  import McpSection from '$lib/mcp/McpSection.svelte';
  import NotificationsSection from '$lib/notifications/NotificationsSection.svelte';
  import PaletteRow from '$lib/palette/PaletteRow.svelte';
  import { capabilities } from '$lib/platform/platform';
  import MotionRow from '$lib/theme/MotionRow.svelte';
  import RetentionSection from '$lib/retention/RetentionSection.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import SettingsSection from '$lib/settings/SettingsSection.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import IntegrationsSection from '$lib/integrations/IntegrationsSection.svelte';
  import StayAwakeRows from '$lib/stay-awake/StayAwakeRows.svelte';
  import ThemeRow from '$lib/theme/ThemeRow.svelte';
  import TypefaceRows from '$lib/typeface/TypefaceRows.svelte';
  import DesktopRows from '$lib/updates/DesktopRows.svelte';
  import MachineUpdatesSection from '$lib/updates/machines/MachineUpdatesSection.svelte';
  import { useExtensions } from '$lib/extensions/store.svelte';
  import VoiceRows from '$lib/voice/VoiceRows.svelte';
  import VpnSection from '$lib/vpn/VpnSection.svelte';
  import PageHeader from '$lib/page/PageHeader.svelte';
  import { resolve as entrance } from '$lib/motion/roles/resolve';
  import SettingsNavigation from './SettingsNavigation.svelte';
  import { sectionSelection } from './selection.svelte';
  import OutsideConnections from './OutsideConnections.svelte';
  import SettingsSearch from './SettingsSearch.svelte';
  import SettingsFile from '$lib/settings/SettingsFile.svelte';
  import { SECTIONS, indexOf } from './index';
  import { phoneLayout } from '$lib/nav/phone/layout.svelte';
  import PhoneAccount from './phone/PhoneAccount.svelte';
  import PhoneHub from './phone/PhoneHub.svelte';
  import PhoneLeave from './phone/PhoneLeave.svelte';
  import PhoneRunner from './phone/PhoneRunner.svelte';
  import PhoneAppRows from './app/PhoneAppRows.svelte';
  import './phone/settings.css';

  // The desktop rows decide each row themselves; the page only leaves out the section when none can show (UPD-006, LOG-008,
  // BLD-020).
  // The Hub section is desktop only: a browser talks only to the hub that served it (CLI-002, D-5).
  const { updates, commandLine, processLog, builds, keyStore, mcpPermissions, stayAwake, voiceControl, localHub, localModels, runnerReport, agentThreads } = capabilities();
  // The hub on this computer: its section, and its origin for the Stay awake notice (FRN-006, AWK-005, FRN-008).
  // A hub that Anima.ing hosts has no VPN, so the page has no VPN section for it (R-222).
  let linkDevicesShown = $state(false);
  const extensions = useExtensions();
  const hub = useHub();
  const hosted = hubIsHosted(hub.address.origin);
  const hubState = localHub ? new LocalHubWatch(desktopLocalHubShell) : null;
  $effect(() => hubState?.watch());
  const desktopRows = updates || commandLine || processLog || builds;
  // The phone layout has the rows of mockup 7 for Account and Hub, and Leave hub at the end.
  const phone = $derived(phoneLayout());
  const index = $derived(indexOf({ keyStore: phone || keyStore, logs: phone, agentThreads, leave: phone && keyStore, stayAwake, voiceControl: voiceControl && extensions.voiceOn, localModels, desktopRows, mcpPermissions, runnerReport, vpn: !hosted, billing: hosted, remoteAccess: localHub && keyStore, localHub: hubState?.status?.installed === true, linkDevices: linkDevicesShown }));
  // Routes moved to Hosting (HSE-010): an old link to its place in Settings opens it there.
  $effect(() => {
    if (panelPage.active && ['#routes', '#settings-routes'].includes(panelPage.url.hash)) void goto(resolve('/hosting/routes'), { replaceState: true });
  });
  let query = $state('');
  const selection = sectionSelection();
  const active = $derived(index.some((entry) => entry.id === selection.selected) ? selection.selected : SECTIONS.account.id);
  /** The section Integrations reads much of the hub, so it is made when it first shows, and stays from then on. */
  let integrationsMade = $state(false);
  $effect(() => {
    if (active === SECTIONS.integrations.id) integrationsMade = true;
  });
  /** The address names the open integration, so a link to one always opens it, also a second time (ITG-010). */
  function nameIntegration(id: string | null): void {
    // eslint-disable-next-line svelte/no-navigation-without-resolve -- the path comes from resolve(); only the query and the section anchor are added
    void goto(`${resolve('/settings')}${id === null ? '' : `?integration=${encodeURIComponent(id)}`}#${SECTIONS.integrations.id}`, { replaceState: true, keepFocus: true, noScroll: true });
  }
</script>

<div class="settings-page" data-settings-page>
<div class="head" {@attach entrance()}>
  <PageHeader title="Settings">
    {#snippet actions()}<SettingsSearch bind:value={query} />{/snippet}
  </PageHeader>
</div>

<div class="settings" class:wide={active === SECTIONS.integrations.id}>
<SettingsNavigation entries={index} current={active} onselect={selection.select} {query} />
<div class="page">

  <!-- Keep inactive panels mounted so changing category preserves unsaved form values. -->
  <div class="panel" hidden={active !== SECTIONS.account.id}>
    <SettingsSection {...SECTIONS.account}>
      {#if phone}<PhoneAccount />{:else}<SignOutRow />{/if}
      {#if phone}
        <!-- A phone row as the ones above it: the name, and a chevron to its page (mockup 7). -->
        <a class="phone-kv" href={resolve('/device')}><span>Command-line sign-in</span><span class="v"><Icon name="carbon:chevron-right" size="sm" /></span></a>
      {:else}
      <SettingRow label="Command-line sign-in">
        {#snippet hint()}<p class="hint">Approve a sign-in from a terminal and see the sessions on this hub.</p>{/snippet}
        <a class="row-link" href={resolve('/device')}>Open<Icon name="carbon:arrow-right" size="sm" /></a>
      </SettingRow>
      {/if}
      <BuilderSettings />
      <PhoneAppRows {hosted} />
    </SettingsSection>
  </div>

  {#if hosted}
    <div class="panel" hidden={active !== SECTIONS.billing.id}>
      <SettingsSection {...SECTIONS.billing}>
        <PlanBillingRows read={() => readAccountUsage()} now={() => new Date()} store={capabilities().storePurchases ? appleStore : null} />
      </SettingsSection>
    </div>
  {/if}

  {#if phone}
    <div class="panel" hidden={active !== SECTIONS.hub.id}>
      <SettingsSection {...SECTIONS.hub}><PhoneHub /></SettingsSection>
    </div>
  {:else if keyStore}
    <div class="panel" hidden={active !== SECTIONS.hub.id}>
      <SettingsSection {...SECTIONS.hub}>
        <HubRows />
        {#if localHub}<HubLinkRow />{/if}
      </SettingsSection>
    </div>
  {/if}

  <div class="panel" hidden={active !== SECTIONS.linkDevices.id}><LinkDevicesSection section={SECTIONS.linkDevices} onVisibility={(shown) => { linkDevicesShown = shown; }} /></div>

  <div class="panel" hidden={active !== SECTIONS.notifications.id}>
    <SettingsSection {...SECTIONS.notifications}><NotificationsSection /></SettingsSection>
  </div>

  <div class="panel" hidden={active !== SECTIONS.checkDefaults.id}>
    <SettingsSection {...SECTIONS.checkDefaults}><DefaultsSection /></SettingsSection>
  </div>

  <div class="panel" hidden={active !== SECTIONS.retention.id}>
    <SettingsSection {...SECTIONS.retention}><RetentionSection /></SettingsSection>
  </div>

  <!-- A function of the hub: it shows on every platform (U7 of daemon-and-hub-update-plan.md). -->
  <div class="panel" hidden={active !== SECTIONS.machineUpdates.id}>
    <SettingsSection {...SECTIONS.machineUpdates}>
      {#if active === SECTIONS.machineUpdates.id}<MachineUpdatesSection localHub={localHub && isOnThisComputer(hub.address)} />{/if}
    </SettingsSection>
  </div>

  <!-- This computer (R-224). -->
  {#if localHub && keyStore}
    <div class="panel" hidden={active !== SECTIONS.remoteAccess.id}>
      <SettingsSection {...SECTIONS.remoteAccess}>
        <AccessSetup inline />
      </SettingsSection>
    </div>
  {/if}
  {#if voiceControl && extensions.voiceOn}
    <div class="panel" hidden={active !== SECTIONS.voice.id}>
      <SettingsSection {...SECTIONS.voice}>{#if active === SECTIONS.voice.id}<VoiceRows />{/if}</SettingsSection>
    </div>
  {/if}
  {#if hubState !== null}
    <div class="panel" hidden={active !== SECTIONS.localHub.id}><LocalHubSection section={SECTIONS.localHub} {hubState} /></div>
  {/if}

  <!-- Desktop only: the shell keeps this computer awake (AWK-004). -->
  {#if stayAwake}
    <div class="panel" hidden={active !== SECTIONS.stayAwake.id}>
      <SettingsSection {...SECTIONS.stayAwake}><StayAwakeRows localHub={hubState?.origin ?? null} /></SettingsSection>
    </div>
  {/if}

  <div class="panel" hidden={active !== SECTIONS.appearance.id}>
    <SettingsSection {...SECTIONS.appearance}>
      <SettingsFile />
      <ThemeRow />
      <PaletteRow />
      <MotionRow />
      <TypefaceRows />
    </SettingsSection>
  </div>

  {#if localModels}
    <div class="panel" hidden={active !== SECTIONS.localModels.id}>
      <SettingsSection {...SECTIONS.localModels}>
        {#if active === SECTIONS.localModels.id}<LocalModels origin={hub.address.origin} />{/if}
      </SettingsSection>
    </div>
  {/if}

  {#if runnerReport}
    <div class="panel" hidden={active !== SECTIONS.runner.id}>
      <SettingsSection {...SECTIONS.runner}>
        <PhoneRunner origin={active === SECTIONS.runner.id ? hub.address.origin : undefined} />
      </SettingsSection>
    </div>
  {/if}

  {#if desktopRows}
    <div class="panel" hidden={active !== SECTIONS.updates.id}>
      <SettingsSection {...SECTIONS.updates}><DesktopRows /></SettingsSection>
    </div>
  {/if}

  <!-- Desktop only: the MCP permissions are a file on this computer, which a browser cannot reach (MCP-023). -->
  {#if mcpPermissions}
    <div class="panel" hidden={active !== SECTIONS.mcp.id}>
      <SettingsSection {...SECTIONS.mcp}><McpSection /></SettingsSection>
    </div>
  {/if}

  <!-- Code: its settings are a group of this page (OD-THR61, TC6). -->
  <div class="panel" hidden={active !== SECTIONS.codeAppearance.id}>
    <SettingsSection {...SECTIONS.codeAppearance}><ReaderRows /></SettingsSection>
  </div>

  {#if agentThreads}
    <div class="panel" hidden={active !== SECTIONS.codeShortcuts.id}>
      <SettingsSection {...SECTIONS.codeShortcuts}>
        {#if active === SECTIONS.codeShortcuts.id}<ShortcutReference />{/if}
      </SettingsSection>
    </div>
  {/if}

  {#if agentThreads}
    <div class="panel" hidden={active !== SECTIONS.codeNotifications.id}>
      <SettingsSection {...SECTIONS.codeNotifications}>
        {#if active === SECTIONS.codeNotifications.id}<NoticeRows />{/if}
      </SettingsSection>
    </div>
  {/if}

  <!-- Connections (R-224). -->
  <div class="panel" hidden={active !== SECTIONS.integrations.id}>
    <!-- It draws its own title, on one line with its controls (IT-9). -->
    {#if integrationsMade}
      <IntegrationsSection id={SECTIONS.integrations.id} title={SECTIONS.integrations.title} asked={panelPage.url.searchParams.get('integration')} active={panelPage.active && active === SECTIONS.integrations.id} onopen={nameIntegration} />
    {:else}
      <SettingsSection {...SECTIONS.integrations} open />
    {/if}
  </div>

  <div class="panel" hidden={active !== SECTIONS.apiKeys.id}>
    <SettingsSection {...SECTIONS.apiKeys}><ApiKeysSection /></SettingsSection>
  </div>

  {#if !hosted}
    <div class="panel" hidden={active !== SECTIONS.vpn.id}>
      <SettingsSection {...SECTIONS.vpn}><VpnSection /></SettingsSection>
    </div>
  {/if}

  <div class="panel" hidden={active !== SECTIONS.outside.id}>
    <SettingsSection {...SECTIONS.outside}><OutsideConnections onselect={selection.select} /></SettingsSection>
  </div>

  {#if phone && keyStore}
    <div class="panel" hidden={active !== SECTIONS.leave.id}>
      <SettingsSection {...SECTIONS.leave}><PhoneLeave /></SettingsSection>
    </div>
  {/if}
</div>
</div>
</div>

<style>
  .head {
    margin-block-end: var(--space-6);
  }

  @media (max-width: 767.98px) {
    .head :global(.actions) {
      flex: 1 1 100%;
    }
  }

  .settings {
    display: grid;
    grid-template-columns: calc(var(--space-16) * 3 + var(--space-4)) minmax(0, calc(var(--space-16) * 11));
    gap: var(--space-12);
    align-items: start;
  }

  /* A list with its detail beside it uses the width of the page (ITG-010). */
  .wide {
    grid-template-columns: calc(var(--space-16) * 3 + var(--space-4)) minmax(0, 1fr);
  }

  .panel[hidden] { display: none; }

  .row-link {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    block-size: var(--space-8);
    padding: 0 var(--space-3);
    border-radius: var(--radius-md);
    color: var(--accent);
    font-size: var(--text-md);
    text-decoration: none;
    white-space: nowrap;
  }

  .row-link:hover { background: var(--surface-hover); }

  .row-link:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  /* One section shows at a time, so its label is the panel's title, not an eyebrow between sections. */
  @media (min-width: 768px) {
    .panel :global(section > .label) {
      color: var(--text);
      font-size: var(--text-lg);
      font-weight: var(--weight-medium);
    }
  }

  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    min-inline-size: 0;
  }

  /* The page's own width, not the window's: the app bar and the code panel take some of it. */
  .settings-page { container: settings / inline-size; }

  @container settings (max-inline-size: 960px) {
    .settings {
      grid-template-columns: calc(var(--space-16) * 3) minmax(0, 1fr);
      gap: var(--space-8);
    }
  }

  @container settings (max-inline-size: 600px) {
    .settings {
      grid-template-columns: minmax(0, 1fr);
      gap: min(var(--space-5), 16px);
    }
  }
</style>
