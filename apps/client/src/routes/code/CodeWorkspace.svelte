<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { pageTitle } from '$lib/page/title';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import EmptyState from '$lib/states/EmptyState.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import MobileCode from '$lib/code/mobile/MobileCode.svelte';
  import { isMobile } from '$lib/platform/mobile';
  import DesktopModes from '$lib/code/mode/DesktopModes.svelte';
  import { keepFresh, threadsStore } from '$lib/agent-threads/watch.svelte';
  import { capabilities } from '$lib/platform/platform';
  import NodeCode from '$lib/code/nodes/NodeCode.svelte';
  import { accessApi } from '$lib/access/api';
  import { providePromptStash, stashKey } from '$lib/code/composer/stash/store';
  import { readLimits } from '$lib/code/limits/api';
  import { provideLimits } from '$lib/code/limits/context';
  import { readNodes } from '$lib/code/node-choice/api';
  import { provideNodeChoice } from '$lib/code/node-choice/context';
  import { nodesRead } from '$lib/code/inbox/nodes/api';
  import { provideNodes } from '$lib/code/inbox/nodes/context';
  import { provideTermsHere } from '$lib/code/terms/context';
  import { confirmHere } from '$lib/code/terms/gate.svelte';
  import { termsProgram } from '$lib/code/terms/place';
  import { thisComputerDevice } from '$lib/desktop/daemon/state.svelte';
  import { useHub } from '$lib/hub/context';
  import { botsApi } from '$lib/code/bots/api';
  import { BotsState } from '$lib/code/bots/bots.svelte';
  import BotForm from '$lib/code/bots/form/BotForm.svelte';
  import '$lib/code/mobile/bots/phone.css';
  import { provideBots } from '$lib/code/bots/context';
  import { sessionsApi } from '$lib/code/sessions/api';
  import { SessionsState } from '$lib/code/sessions/sessions.svelte';
  import { provideSessions } from '$lib/code/sessions/context';

  const client = capabilities();
  const here = client.agentThreads;
  const hub = useHub();
  const access = accessApi(hub);
  providePromptStash(async () => {
    const result = await access.me();
    const id = result.ok ? result.value.id : undefined;
    return typeof id === 'string' && id.trim() !== '' && id.length <= 128 ? stashKey(hub.address.origin, id) : null;
  });
  const mobile = isMobile(navigator);
  const phone = client.deviceLink && mobile;
  const store = threadsStore();
  provideLimits(() => readLimits(hub));
  provideNodes(nodesRead(hub, () => thisComputerDevice.id));
  provideTermsHere((word) => {
    const program = termsProgram(word);
    return program === null ? Promise.resolve({ ok: true, value: true }) : confirmHere(hub, { device: thisComputerDevice.id, program }, localStorage);
  });
  const bots = new BotsState(botsApi(hub));
  provideBots(bots);
  // Settings > Integrations leads to a new bot (IT-9). The address loses the word, so a return does not open the form again.
  $effect(() => {
    if (!page.active || page.url.searchParams.get('bot') !== 'new') return;
    void goto(resolve('/code'), { replaceState: true, keepFocus: true });
    if (!bots.loaded) void bots.load();
    bots.editing = 'new';
  });
  provideSessions(new SessionsState(sessionsApi(hub)));
  let localProject = $state(false);
  function showNodes(): void {
    localProject = false;
    remote = true;
  }
  function createHere(): void {
    localProject = true;
    remote = false;
  }
  import type { OpenNode } from '$lib/code/nodes/workspace/phone';
  let projectNode = $state<OpenNode>();
  let remote = $state(!here && !mobile);
  /** The node that the start question chose; the node view opens on it (TH182). */
  let startOn = $state('');
  provideNodeChoice({ read: () => readNodes(hub, navigator.platform), choose: (device) => { startOn = device; showNodes(); } });
  $effect(() => (here ? keepFresh(store) : undefined));
</script>

<svelte:head>{#if page.active}<title>{pageTitle('Code')}</title>{/if}</svelte:head>

{#if remote && !(phone && page.url.searchParams.has('thread'))}
  <NodeCode {phone} {projectNode} {startOn} oncreatehere={here && store.live !== null && store.live.linked !== false ? createHere : undefined} onlocal={here || mobile ? () => (remote = false) : undefined} returnLabel={phone ? 'Close and return to Code' : 'Code on this computer'} />
{/if}

{#if here}
  <div hidden={remote} inert={remote} class="desktop-code">
    <DesktopModes active={page.active && !remote} {store} {localProject} onnodes={showNodes} />
  </div>
{:else if !phone && !remote}
  <EmptyState title="Open Code in Anima" line="Code currently shows threads started by Anima on this computer. Open the desktop app on that computer.">
    {#snippet action()}<FormButton onclick={() => (remote = true)}>Code on a node</FormButton>{/snippet}
  </EmptyState>
{/if}

<!-- Keep the mobile draft mounted while managing a node. -->
{#if phone && !here}
  <div hidden={remote && !page.url.searchParams.has('thread')}>
    <MobileCode openNode={(node) => { projectNode = node; remote = true; }} onnodes={() => { projectNode = undefined; remote = true; }} />
  </div>
{/if}

<!--
  One form of a bot for each view of Code. It shows over the page, so the section Bots, the page of a bot and the card of
  a draft in any thread open it (THR-295), also while the inbox shows its search or a phone shows a thread. The phone
  draws it as a sheet.
-->
{#if bots.loaded}<BotForm {bots} solid={phone && !here} />{/if}

<style>
  .desktop-code:not([hidden]) { display: contents; }
</style>
