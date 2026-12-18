<script lang="ts">
  import { onDestroy } from 'svelte';
  import { models } from '$lib/code/mode/plain/native';
  import { cancelChat, sendChat } from '$lib/desktop/model-chat';
  import FormButton from '$lib/forms/FormButton.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';

  const { origin }: { origin: string } = $props();
  const prompt = 'Explain how rain forms in exactly 100 English words. Use plain text.';
  let choices = $state<string[]>([]);
  let model = $state('');
  let searching = $state(false);
  let active = $state<string>();
  let stopping = $state(false);
  let status = $state('');
  let results = $state<{ model: string; first: number; elapsed: number; speed: string }[]>([]);

  async function refresh(): Promise<void> {
    searching = true;
    status = 'Checking local servers…';
    const { ids, problem } = await models(origin);
    choices = ids.filter((id) => /^@(ollama|lmstudio|local)\//.test(id));
    if (!choices.includes(model)) model = choices[0] ?? '';
    status = problem || (model ? '' : 'No local models found. Start a local server and refresh.');
    searching = false;
  }

  async function run(): Promise<void> {
    if (active || searching || !choices.includes(model)) return;
    const requestId = crypto.randomUUID();
    active = requestId;
    const input = { origin, model, requestId, temperature: 0, messages: [{ role: 'user', content: prompt }] } as const;
    status = 'Waiting for the first token…';
    let first: number | undefined;
    let characters = 0;
    const start = performance.now();
    try {
      await sendChat(input, (text) => {
        if (!text || stopping || active !== requestId) return;
        first ??= performance.now() - start;
        characters += text.length;
        status = 'Measuring response…';
      }, () => undefined);
      if (stopping) return;
      if (first === undefined) {
        status = 'The model returned no text. Try another model.';
        return;
      }
      const elapsed = performance.now() - start;
      const speed = elapsed > 0 ? (characters / 4 * 1000 / elapsed).toFixed(1) : '—';
      const result = { model: input.model, first: Math.round(first), elapsed: Math.round(elapsed), speed };
      results = [result, ...results.filter((row) => row.model !== input.model)];
      status = 'Benchmark complete.';
    } catch {
      status = 'Benchmark failed. Check the local server and refresh models.';
    } finally {
      if (stopping) status = 'Benchmark cancelled.';
      active = undefined;
      stopping = false;
    }
  }

  async function stop(): Promise<void> {
    if (!active || stopping) return;
    const requestId = active;
    stopping = true;
    status = 'Stopping benchmark…';
    try {
      await cancelChat(requestId);
    } catch {
      if (active !== requestId) return;
      stopping = false;
      status = 'Could not stop the benchmark. Try cancelling again.';
    }
  }

  onDestroy(() => { void stop(); });
</script>

<SettingRow label="Model benchmark" stacked>
  {#snippet hint()}
    <p class="hint">Each run sends only this test prompt to the selected server and may load the model into memory. Results last until you leave this page.</p>
    <p class="hint">“{prompt}”</p>
  {/snippet}
  <div class="actions">
    <FormButton disabled={searching || !!active} onclick={refresh}>{choices.length ? 'Refresh models' : 'Find local models'}</FormButton>
    {#if choices.length}
      <select aria-label="Benchmark model" bind:value={model} disabled={searching || !!active}>
        {#each choices as id (id)}<option value={id}>{id}</option>{/each}
      </select>
      {#if active}
        <FormButton disabled={stopping} onclick={stop}>Cancel benchmark</FormButton>
      {:else}
        <FormButton disabled={searching} onclick={run}>Run benchmark</FormButton>
      {/if}
    {/if}
  </div>
  <p role="status">{status}</p>
  {#if results.length}
    <table>
      <caption>Latest run per model. First token uses the first text received. Speed assumes four characters per token and includes loading time.</caption>
      <thead><tr><th>Model</th><th>First token</th><th>Total time</th><th>Est. tokens/s</th></tr></thead>
      <tbody>
        {#each results as row (row.model)}
          <tr><th scope="row">{row.model}</th><td>{row.first} ms</td><td>{row.elapsed} ms</td><td>{row.speed}</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
</SettingRow>

<style>
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  select {
    max-inline-size: 100%;
    min-inline-size: 0;
  }

  table {
    inline-size: 100%;
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
    text-align: end;
  }

  caption, th:first-child {
    text-align: start;
  }

  th, td {
    padding: var(--space-1);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }
</style>
