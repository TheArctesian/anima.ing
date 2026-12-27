<script lang="ts">
  import { onDestroy, tick, untrack } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import type { Container } from '../api';
  import { ACTIONS, actionEnded, actionMessage, type Action, type ActionStatus, type ContainerActionCalls } from './api';

  type Observation = { container: Container } | { missing: true } | { problem: string };

  const HEALTH: Readonly<Record<Container['health'], string>> = {
    HEALTHY: 'Healthy', UNHEALTHY: 'Unhealthy', STARTING: 'Starting', NONE: 'No health check reported',
  };

  interface Props {
    calls: ContainerActionCalls;
    deviceId: string;
    deviceName: string;
    containerId: string;
    name: string;
    returnTo: () => HTMLElement | undefined;
    onClose: () => void;
    observe: () => Promise<HubResult<readonly Container[]> | null>;
  }
  const { calls, deviceId, deviceName, containerId, name, returnTo, onClose, observe }: Props = $props();
  const focusAfterClose = untrack(() => returnTo);
  let chosen = $state<Action | ''>('');
  let status = $state<ActionStatus | null>(null);
  let problem = $state('');
  let sending = $state(false);
  let checking = $state(false);
  let readingHealth = $state(false);
  let observation = $state.raw<Observation | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let closed = false;
  let resultText = $state<HTMLElement>();
  let healthRegion = $state<HTMLElement>();

  // Only replace keyboard focus lost with a disappearing footer button.
  async function submit(event: MouseEvent, request: () => Promise<void>): Promise<void> {
    const button = event.currentTarget;
    await request();
    await tick();
    if (closed || event.detail !== 0 || !(button instanceof HTMLElement) || button.isConnected) return;
    if (document.activeElement === document.body) {
      const target = request === readHealth ? healthRegion : resultText;
      target?.focus();
    }
  }

  onDestroy(() => {
    closed = true;
    clearTimeout(timer);
  });

  function checkLater(): void {
    clearTimeout(timer);
    timer = setTimeout(() => void read(), 2500);
  }

  async function queue(): Promise<void> {
    if (chosen === '' || sending || status !== null) return;
    sending = true;
    problem = '';
    const answer = await calls.queue(deviceId, containerId, chosen);
    if (closed) return;
    sending = false;
    if (!answer.ok) {
      problem = answer.error.message;
      return;
    }
    status = answer.value;
    follow(answer.value);
  }

  function follow(next: ActionStatus): void {
    if (actionEnded(next)) void readHealth();
    else checkLater();
  }

  async function readHealth(): Promise<void> {
    if (closed || readingHealth) return;
    readingHealth = true;
    const result = await observe();
    if (closed) return;
    readingHealth = false;
    if (result === null || !result.ok) {
      observation = { problem: result?.error.message ?? 'The latest container health could not be confirmed.' };
      return;
    }
    const container = result.value.find((item) => item.id === containerId);
    observation = container === undefined ? { missing: true } : { container };
  }

  async function read(): Promise<void> {
    if (status === null || checking || actionEnded(status)) return;
    clearTimeout(timer);
    timer = undefined;
    checking = true;
    const id = status.id;
    const answer = await calls.status(id);
    if (closed) return;
    checking = false;
    if (!answer.ok || answer.value?.id !== id) {
      problem = 'The action result is unavailable. Check its status again.';
      return;
    }
    problem = '';
    status = answer.value;
    follow(answer.value);
  }
</script>

<Modal open reflow solid centered icon="carbon:bare-metal-server" title="{name} on {deviceName}" preset="md" onClose={() => { if (!sending) onClose(); }} returnTo={focusAfterClose}>
  {#if status === null}
    <label class="choice">Action
      <Select bind:value={chosen} disabled={sending}>
        <option value="" disabled>Choose action</option>
        {#each ACTIONS as action (action.value)}
          <option value={action.value}>{action.label}</option>
        {/each}
      </Select>
    </label>
    {#if chosen === 'STOP' || chosen === 'RESTART'}
      <p class="impact"><Icon name="carbon:warning" /> This can interrupt requests to the container.</p>
    {/if}
  {:else}
    <div class="receipt">
      <div><h3>Requested action</h3><strong>{ACTIONS.find((action) => action.value === chosen)?.label}</strong></div>
      <div>
        <h3>Action status</h3>
        <p bind:this={resultText} tabindex="-1" role="status" class="result" class:failure={status.state === 'failed'}>{actionMessage(status)}</p>
      </div>
    </div>
    {#if actionEnded(status)}
      <section bind:this={healthRegion} tabindex="-1" aria-label="Current container health">
        <h3>Current container health</h3>
        {#if readingHealth || observation === null}<p role="status">Reading {deviceName}…</p>
        {:else if 'container' in observation}
          {@const latest = observation.container}
          <p class="health" class:failure={latest.health === 'UNHEALTHY'} class:healthy={latest.health === 'HEALTHY'}>
            <Icon name="carbon:activity" /><b>{HEALTH[latest.health]}</b>
            {#if latest.status}<span class="note">{latest.status}</span>{/if}
          </p>
        {:else if 'missing' in observation}
          <p>The device no longer lists this container ID.</p>
        {:else}<p class="error" role="alert">{observation.problem}</p>{/if}
      </section>
    {/if}
  {/if}
  {#if problem !== ''}<p class="error" role="alert">{problem}</p>{/if}
  <dl>
    <div><dt>Container ID</dt><dd><code>{containerId}</code></dd></div>
    {#if status !== null}<div><dt>Action ID</dt><dd><code>{status.id}</code></dd></div>{/if}
  </dl>
  {#snippet footer()}
    <FormButton data-autofocus aria-disabled={sending} onclick={onClose}>{status === null ? 'Cancel' : 'Close'}</FormButton>
    {#if status === null}
      <FormButton
        tone={chosen === 'STOP' ? 'danger' : 'primary'}
        busy={sending}
        aria-disabled={chosen === ''}
        onclick={(event) => void submit(event, queue)}
      >{chosen === '' ? 'Queue action' : `Queue ${chosen.toLowerCase()}`}</FormButton>
    {:else if problem !== ''}
      <FormButton busy={checking} onclick={(event) => void submit(event, read)}>Check status</FormButton>
    {:else if observation !== null && 'problem' in observation}
      <FormButton busy={readingHealth} onclick={(event) => void submit(event, readHealth)}>Read health again</FormButton>
    {/if}
  {/snippet}
</Modal>

<style>
  .choice, dl, dl div { display: grid; gap: var(--space-2); }
  .choice { font-weight: var(--weight-medium); }
  .result:focus-visible, section:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--space-1);
    border-radius: var(--radius-sm);
  }
  .receipt {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
    gap: var(--space-3);
    padding: var(--space-3);
    background: var(--surface-sunken);
    border-radius: var(--radius-md);
  }
  h3, dt, .note {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-regular);
  }
  h3, dd, p { margin: 0; }
  h3 { margin-block-end: var(--space-1); }
  strong, .result { font-weight: var(--weight-medium); }
  section, .error { margin-block-start: var(--space-4); }
  .impact, .health { display: flex; align-items: center; gap: var(--space-2); }
  .health { flex-wrap: wrap; }
  .note { overflow-wrap: anywhere; }
  .impact {
    margin-block-start: var(--space-3);
    background: var(--status-warning-tint);
    color: var(--status-warning-text);
    font-size: var(--text-sm);
    padding: var(--space-3);
    border-radius: var(--radius-md);
  }
  .error, .failure { color: var(--status-down-text); }
  .healthy { color: var(--status-up-text); }
  dl {
    margin: var(--space-4) 0 0;
    border-block-start: var(--border-thin) solid var(--border-subtle);
    padding-block-start: var(--space-3);
  }
  dl div { gap: var(--space-1); }
  code { font-family: var(--font-mono); font-size: var(--text-xs); overflow-wrap: anywhere; user-select: all; }
</style>
