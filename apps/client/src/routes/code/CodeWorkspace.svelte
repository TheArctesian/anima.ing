<script lang="ts">
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import EmptyState from '$lib/states/EmptyState.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import MobileCode from '$lib/code/mobile/MobileCode.svelte';
  import { isMobile } from '$lib/platform/mobile';
  import CodePage from '$lib/code/chat/CodePage.svelte';
  import DesktopModes from '$lib/code/mode/DesktopModes.svelte';
  import { chatModeEnabled } from '$lib/code/mode/preference';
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
  import { thisComputerDevice } from '$lib/desktop/daemon/state.svelte';
  import { useHub } from '$lib/hub/context';
  import { botsApi } from '$lib/code/bots/api';
  import { BotsState } from '$lib/code/bots/bots.svelte';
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
  provideBots(new BotsState(botsApi(hub)));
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
  let chatEnabled = $state(here && chatModeEnabled());
  // Storage events only reach other windows. Settings may have changed in this one.
  $effect(() => { if (page.active) chatEnabled = here && chatModeEnabled(); });
  $effect(() => (here ? keepFresh(store) : undefined));
</script>

<svelte:window onstorage={() => (chatEnabled = here && chatModeEnabled())} />

{#if remote && !(phone && page.url.searchParams.has('thread'))}
  <NodeCode {phone} {projectNode} {startOn} oncreatehere={here && store.live !== null && store.live.linked !== false ? createHere : undefined} onlocal={here || mobile ? () => (remote = false) : undefined} returnLabel={phone ? 'Close and return to Code' : 'Code on this computer'} />
{/if}

{#if here}
  <div hidden={remote} inert={remote} class="desktop-code">
  {#if chatEnabled}
    <DesktopModes active={page.active && !remote} {store} {localProject} onnodes={showNodes} />
  {:else}
    <CodePage active={page.active && !remote} {store} {localProject} onnodes={showNodes} />
  {/if}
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

<style>
  .desktop-code:not([hidden]) { display: contents; }
</style>
