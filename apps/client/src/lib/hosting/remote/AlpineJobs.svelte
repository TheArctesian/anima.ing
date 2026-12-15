<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { AndroidHost } from './inventory.svelte';
  import type { JobInput } from './api';

  let { host }: { host: AndroidHost } = $props();
  const choices = $derived(['lower', 'upper', 'sort', 'reverse', 'unique', 'counts', 'lines', 'words', 'bytes', 'sha256', 'base64', 'gzip'].filter((item) => !host.machine.iosNode || !['counts', 'gzip'].includes(item)));
  let steps = $state(['lower', 'sort', 'unique']);
  let step = $state('lines');
  let input = $state('');
  let opened = $state(false);
  let busy = $state(false);
  let error = $state('');
  let history = $state<Awaited<ReturnType<AndroidHost['jobs']>>>();
  const bytes = $derived(new TextEncoder().encode(input).length);
  const active = $derived(history?.filter((item) => item.state === 'running').length ?? 0);

  function display(encoded: string) {
    try {
      const data = Uint8Array.from(atob(encoded), (c) => c.charCodeAt(0));
      const text = new TextDecoder('utf-8', { fatal: true }).decode(data);
      if (!text.includes('\0')) return text;
    } catch { /* Binary output is available as base64. */ }
    return `Base64 · ${encoded}`;
  }

  async function request(action: string, job?: JobInput) {
    if (busy) return;
    busy = true;
    error = '';
    try {
      history = await host.jobs(action, job).catch(() => undefined);
      if (!history) error = 'No confirmation. Check the phone and refresh history before retrying.';
    } finally {
      busy = false;
    }
  }

  $effect(() => {
    if (!opened || !active) return;
    const timer = window.setInterval(() => {
      if (!document.hidden) void request('jobs');
    }, 600);
    return () => window.clearInterval(timer);
  });
</script>

<details ontoggle={(event) => { opened = event.currentTarget.open; if (opened) void request('jobs'); }}>
  <summary>Submit a job and view history</summary>
  <p>Each step reads the previous result. {host.machine.iosNode ? 'Unique groups adjacent lines.' : 'Unique and counts group adjacent lines.'} Reverse sorts descending.</p>
  <div>
    {#each steps as name, i (i)}
      <FormButton onclick={() => steps.splice(i, 1)}>{i + 1}. {name} ×</FormButton>
    {/each}
    <select aria-label={host.machine.iosNode ? 'iOS step' : 'Alpine step'} bind:value={step}>
      {#each choices as choice (choice)}<option>{choice}</option>{/each}
    </select>
    <FormButton disabled={steps.length >= 16} onclick={() => steps.push(step)}>Add step</FormButton>
  </div>
  <label>Standard input
    <textarea rows="4" bind:value={input} placeholder="Enter text for the first step"></textarea>
  </label>
  <p>{bytes} / 4,096 bytes · {steps.length} / 16 steps · 15 seconds maximum</p>
  <div>
    <FormButton tone="primary" disabled={!history || busy || !steps.length || bytes > 4096 || active >= 2 || host.busy || host.status?.paused}
      onclick={() => request('submit-job', { id: crypto.randomUUID(), steps: [...steps], input })}>Submit job</FormButton>
    <FormButton disabled={busy} onclick={() => request('jobs')}>Refresh history</FormButton>
  </div>
  <p role="status">{error || (host.machine.iosNode ? 'Last eight jobs. Leaving Anima clears results.' : 'Last eight jobs on this phone. Stopping Alpine clears history and output.')}</p>
  {#each history ?? [] as job (job.id)}
    <article>
      <strong>{job.state} · {job.completed}/{job.steps.length}</strong> · {job.steps.join(' → ')}
      <small>{job.id}</small>
      {#if job.state === 'running'}
        <FormButton disabled={busy} onclick={() => request('cancel-job', { id: job.id, steps: [], input: '' })}>Cancel job</FormButton>
      {/if}
      {#if job.completed}<pre>{display(job.output)}</pre>{/if}
    </article>
  {/each}
</details>

<style>
  summary { cursor: pointer; }
  div { display: flex; flex-wrap: wrap; gap: var(--space-2); }
  label, small { display: block; margin-block: var(--space-2); }
  textarea { box-sizing: border-box; inline-size: 100%; resize: vertical; }
  article { padding-block: var(--space-2); overflow-wrap: anywhere; }
  pre { white-space: pre-wrap; }
</style>
