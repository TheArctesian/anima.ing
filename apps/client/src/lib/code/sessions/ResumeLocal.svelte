<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { SessionReference, SessionsApi } from './api';
  import { startedWords } from './start/start';

  const { session, api }: { session: SessionReference; api: SessionsApi } = $props();
  const folderId = $props.id();
  let prompt = $state('');
  let busy = $state(false);
  let done = $state(false);
  let message = $state('');
  let folders = $state<string[]>([]);
  let folder = $state('');
  onMount(() => {
    let active = true;
    if (session.repository) void api.choices().then((result) => {
      if (!active || !result.ok) return;
      const matches = result.value.targets.filter((target) => target.device === session.deviceId
        && target.project === session.repository && target.program === session.program);
      folders = [...new Set(matches.map((target) => target.folder))];
    });
    return () => { active = false; };
  });
  let attempt: { folder: string; prompt: string; launch: string } | null = null;

  async function resume(): Promise<void> {
    const { id, deviceId, repository, localModel, program } = session;
    if (busy || done || !prompt.trim() || !localModel || !repository || (program !== 'codex' && program !== 'claude_code')) return;
    if (folders.length > 1 && !folder) return;
    if (attempt?.prompt !== prompt || attempt.folder !== folder) attempt = { folder, prompt, launch: crypto.randomUUID() };
    busy = true;
    message = '';
    const result = await api.start({
      launch: attempt.launch, device: deviceId, project: repository, program, prompt,
      ...(folder && { folder }), access: 'local_ask', localModel, continues: id,
    });
    busy = false;
    if (!result.ok) {
      message = result.error.message;
      return;
    }
    const status = startedWords(result.value.state, result.value.cause, deviceId);
    done = status.done;
    message = status.words;
    attempt = null;
  }
</script>

<section aria-label="Resume local session">
  <span>{session.localModel} · Ask mode</span>
  {#if !session.repository}
    <p>To resume, this computer needs to share the project repository.</p>
  {:else if !done}
    {#if folders.length > 1}
      <label for={folderId}>Original project folder
        <Select id={folderId} wrap bind:value={folder} disabled={busy}>
          <option value="">Select a folder</option>
          {#each folders as path (path)}<option value={path}>{path}</option>{/each}
        </Select>
      </label>
    {/if}
    <textarea aria-label="Next prompt" placeholder="Continue this session…" bind:value={prompt} disabled={busy}></textarea>
    <FormButton size="sm" onclick={resume} disabled={busy || !prompt.trim() || (folders.length > 1 && !folder)}>{busy ? 'Resuming…' : 'Resume session'}</FormButton>
  {/if}
  {#if message}<p role="status">{message}</p>{/if}
</section>

<style>
  section {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    justify-items: start;
    overflow-wrap: anywhere;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  label {
    --control-md: max(var(--control-lg), var(--target-min-touch));
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1);
    inline-size: 100%;
    container-type: inline-size;
    font-size: var(--code-text-body);
  }

  textarea {
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2);
    background: var(--surface-raised);
    color: inherit;
    font: inherit;
    border-radius: var(--radius-md);
  }
</style>
