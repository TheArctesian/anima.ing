<script lang="ts">
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import DraftThread from '../../draft/DraftThread.svelte';
  import type { ThreadDraft } from '../../draft/thread-draft.svelte';
  import type { Project } from '../../inbox/inbox';
  import HandoffPreview from '../handoff/HandoffPreview.svelte';
  import type { HandoffState } from '../handoff/state.svelte';

  const {
    draft, live, projects, active, onStarted, onCancelHandoff, notificationWaiting,
    handoff, showHandoff, onPrepareHandoff,
  }: {
    draft: ThreadDraft | null;
    live: LiveThreads | null;
    projects: readonly Project[];
    active: boolean;
    onStarted: (id: string) => void;
    onCancelHandoff: () => void;
    notificationWaiting: boolean;
    handoff: HandoffState;
    showHandoff: boolean;
    onPrepareHandoff: () => void;
  } = $props();
</script>

{#if draft !== null && live !== null}
  <div class="slot" hidden={!active} inert={!active}>
    {#if notificationWaiting}<p class="notice" role="status">Finish or close this draft to open the notified thread.</p>{/if}
    <DraftThread {draft} {live} {projects} {active} {onStarted} {onCancelHandoff} />
  </div>
{/if}

{#if showHandoff && handoff.selection !== undefined}
  <HandoffPreview selection={handoff.selection} problem={handoff.problem()}
    onPrepare={onPrepareHandoff} onClose={() => { handoff.selection = undefined; }} />
{/if}

<style>
  .slot:not([hidden]) { display: contents; }

  .notice {
    margin: var(--space-3);
    color: var(--text-secondary);
  }
</style>
