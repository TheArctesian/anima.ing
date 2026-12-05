<script lang="ts">
  import ApiKeysSection from '$lib/api-keys/ApiKeysSection.svelte';
  import DefaultsSection from '$lib/checks/defaults/DefaultsSection.svelte';
  import SignOutRow from '$lib/access/SignOutRow.svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { useHub } from '$lib/hub/context';
  import HubRows from '$lib/hub-address/HubRows.svelte';
  import HubLinkRow from '$lib/link/HubLinkRow.svelte';
  import LinkDevicesSection from '$lib/link/LinkDevicesSection.svelte';
  import AccessSetup from '$lib/link/ports/AccessSetup.svelte';
  import { desktopLocalHubShell, LocalHubWatch } from '$lib/local-hub/local-hub.svelte';
  import LocalHubSection from '$lib/local-hub/LocalHubSection.svelte';
  import ReaderRows from '$lib/code/settings/ReaderRows.svelte';
  import McpSection from '$lib/mcp/McpSection.svelte';
  import NotificationsSection from '$lib/notifications/NotificationsSection.svelte';
  import PaletteRow from '$lib/palette/PaletteRow.svelte';
  import { capabilities } from '$lib/platform/platform';
  import MotionRow from '$lib/theme/MotionRow.svelte';
  import RetentionSection from '$lib/retention/RetentionSection.svelte';
  import SettingsSection from '$lib/settings/SettingsSection.svelte';
  import SourcesSection from '$lib/sources/SourcesSection.svelte';
  import StayAwakeRows from '$lib/stay-awake/StayAwakeRows.svelte';
  import ThemeRow from '$lib/theme/ThemeRow.svelte';
  import TypefaceRows from '$lib/typeface/TypefaceRows.svelte';
  import DesktopRows from '$lib/updates/DesktopRows.svelte';
  import VpnSection from '$lib/vpn/VpnSection.svelte';
  import PageHeader from '$lib/page/PageHeader.svelte';
  import { resolve as entrance } from '$lib/motion/roles/resolve';
  import SettingsNavigation from './SettingsNavigation.svelte';
  import SettingsFile from '$lib/settings/SettingsFile.svelte';
  import { SECTIONS, indexOf } from './index';
  import { phoneLayout } from '$lib/nav/phone/layout.svelte';
  import PhoneAccount from './phone/PhoneAccount.svelte';
  import PhoneHub from './phone/PhoneHub.svelte';
  import PhoneLeave from './phone/PhoneLeave.svelte';
  import PhoneRunner from './phone/PhoneRunner.svelte';
  import './phone/settings.css';

  // The desktop rows decide each row themselves; the page only leaves out the section when none can show (UPD-006, LOG-008,
  // BLD-020).
  // The Hub section is desktop only: a browser talks only to the hub that served it (CLI-002, D-5).
  const { updates, commandLine, processLog, builds, keyStore, mcpPermissions, stayAwake, localHub, runnerReport } = capabilities();
  // The hub on this computer: its section, and its origin for the Stay awake notice (FRN-006, AWK-005, FRN-008).
  // A hub that Anima.ing hosts has no VPN, so the page has no VPN section for it (R-222).
  let linkDevicesShown = $state(false);
  const hub = useHub();
  const vpnShown = !hubIsHosted(hub.address.origin);
  const hubState = localHub ? new LocalHubWatch(desktopLocalHubShell) : null;
  $effect(() => hubState?.watch());
  const desktopRows = updates || commandLine || processLog || builds;
  // The phone layout has the rows of mockup 7 for Account and Hub, and Leave hub at the end.
  const phone = $derived(phoneLayout());
  const index = $derived(indexOf({ keyStore: phone || keyStore, extensions: phone, leave: phone && keyStore, stayAwake, desktopRows, mcpPermissions, runnerReport, vpn: vpnShown, remoteAccess: localHub && keyStore, localHub: hubState?.status?.installed === true, linkDevices: linkDevicesShown }));
  // Routes moved to Hosting (HSE-010): an old link to its place in Settings opens it there.
  $effect(() => {
    if (['#routes', '#settings-routes'].includes(location.hash)) void goto(resolve('/hosting/routes'), { replaceState: true });
  });
  let selected = $state(location.hash.slice(1) || SECTIONS.account.id);
  const active = $derived(index.some((entry) => entry.id === selected) ? selected : SECTIONS.account.id);
  function select(id: string): void {
    selected = id;
    history.pushState(history.state, '', `#${id}`);
  }
  $effect(() => {
    const changed = () => { selected = location.hash.slice(1) || SECTIONS.account.id; };
    window.addEventListener('hashchange', changed);
    window.addEventListener('popstate', changed);
    return () => {
      window.removeEventListener('hashchange', changed);
      window.removeEventListener('popstate', changed);
    };
  });
</script>

<div data-settings-page>
<div class="head" {@attach entrance()}>
  <PageHeader title="Settings" eyebrow={{ text: 'This computer and the hub', icon: 'carbon:settings' }} />
</div>

<div class="settings">
<SettingsNavigation entries={index} current={active} onselect={select} />
<div class="page">

  <!-- Keep inactive panels mounted so changing category preserves unsaved form values. -->
  <div class="panel" hidden={active !== SECTIONS.account.id}>
    <SettingsSection {...SECTIONS.account}>
      {#if phone}<PhoneAccount />{:else}<SignOutRow />{/if}
      <a class="settings-link" href={resolve("/device")}>Command-line approval and sessions →</a>
    </SettingsSection>
  </div>

  {#if phone}
    <div class="panel" hidden={active !== SECTIONS.hub.id}>
      <SettingsSection {...SECTIONS.hub}>
        <PhoneHub />
      </SettingsSection>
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
    <SettingsSection {...SECTIONS.notifications}>
      <NotificationsSection />
    </SettingsSection>
  </div>

  <div class="panel" hidden={active !== SECTIONS.checkDefaults.id}>
    <SettingsSection {...SECTIONS.checkDefaults}>
      <DefaultsSection />
    </SettingsSection>
  </div>

  <div class="panel" hidden={active !== SECTIONS.retention.id}>
    <SettingsSection {...SECTIONS.retention}>
      <RetentionSection />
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
  {#if hubState !== null}
    <div class="panel" hidden={active !== SECTIONS.localHub.id}><LocalHubSection section={SECTIONS.localHub} {hubState} /></div>
  {/if}

  <!-- Desktop only: the shell keeps this computer awake (AWK-004). -->
  {#if stayAwake}
    <div class="panel" hidden={active !== SECTIONS.stayAwake.id}>
      <SettingsSection {...SECTIONS.stayAwake}>
        <StayAwakeRows localHub={hubState?.origin ?? null} />
      </SettingsSection>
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

  {#if runnerReport}
    <div class="panel" hidden={active !== SECTIONS.runner.id}>
      <SettingsSection {...SECTIONS.runner}>
        <PhoneRunner />
      </SettingsSection>
    </div>
  {/if}

  {#if desktopRows}
    <div class="panel" hidden={active !== SECTIONS.updates.id}>
      <SettingsSection {...SECTIONS.updates}>
        <DesktopRows />
      </SettingsSection>
    </div>
  {/if}

  <!-- Desktop only: the MCP permissions are a file on this computer, which a browser cannot reach (MCP-023). -->
  {#if mcpPermissions}
    <div class="panel" hidden={active !== SECTIONS.mcp.id}>
      <SettingsSection {...SECTIONS.mcp}>
        <McpSection />
      </SettingsSection>
    </div>
  {/if}

  <!-- Code: its settings are a group of this page (OD-THR61, TC6). -->
  <div class="panel" hidden={active !== SECTIONS.codeAppearance.id}>
    <SettingsSection {...SECTIONS.codeAppearance}>
      <ReaderRows />
    </SettingsSection>
  </div>

  <!-- Connections (R-224). -->
  <div class="panel" hidden={active !== SECTIONS.integrations.id}>
    <SettingsSection {...SECTIONS.integrations}>
      <SourcesSection />
    </SettingsSection>
  </div>

  <div class="panel" hidden={active !== SECTIONS.apiKeys.id}>
    <SettingsSection {...SECTIONS.apiKeys}>
      <ApiKeysSection />
    </SettingsSection>
  </div>

  <!-- The extensions have a page of their own, beside Settings in the bar. The phone bar has no place for it
       (MOB-010), so on a phone this section is the way to that page (EXT-001). -->
  {#if phone}
    <div class="panel" hidden={active !== SECTIONS.extensions.id}>
      <SettingsSection {...SECTIONS.extensions}>
        <a class="to-extensions" href={resolve('/extensions')}>Open Extensions</a>
      </SettingsSection>
    </div>
  {/if}

  {#if vpnShown}
    <div class="panel" hidden={active !== SECTIONS.vpn.id}>
      <SettingsSection {...SECTIONS.vpn}>
        <VpnSection />
      </SettingsSection>
    </div>
  {/if}

  {#if phone && keyStore}
    <div class="panel" hidden={active !== SECTIONS.leave.id}>
      <SettingsSection {...SECTIONS.leave}>
        <PhoneLeave />
      </SettingsSection>
    </div>
  {/if}
</div>
</div>
</div>

<style>
  .head {
    margin-block-end: var(--space-8);
  }

  .settings {
    display: grid;
    grid-template-columns: calc(var(--space-16) * 3 + var(--space-4)) minmax(0, calc(var(--space-16) * 11));
    gap: var(--space-12);
    align-items: start;
  }

  .to-extensions {
    display: flex;
    align-items: center;
    min-block-size: var(--target-min-touch);
    color: var(--accent);
  }

  .panel[hidden] { display: none; }
  .settings-link { display: block; padding-block: var(--space-4); color: var(--accent); }

  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    min-inline-size: 0;
  }

  @media (max-width: 1100.98px) {
    .settings {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-5);
    }
  }
</style>
