<script lang="ts">
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import DraftThread from '../../draft/DraftThread.svelte';
  import type { ThreadDraft } from '../../draft/thread-draft.svelte';
  import type { Project } from '../../inbox/inbox';

  const { draft, live, projects, active, onStarted }: {
    draft: ThreadDraft | null;
    live: LiveThreads | null;
    projects: readonly Project[];
    active: boolean;
    onStarted: (id: string) => void;
  } = $props();
</script>

{#if draft !== null && live !== null}
  <div class="slot" hidden={!active} inert={!active}>
    <DraftThread {draft} {live} {projects} {active} {onStarted} />
  </div>
{/if}

<style>
  .slot:not([hidden]) { display: contents; }
</style>
