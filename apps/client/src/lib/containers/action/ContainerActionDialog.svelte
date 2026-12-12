<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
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

<Modal open solid title="{name} on {deviceName}" preset="sm" onClose={() => { if (!sending) onClose(); }} returnTo={focusAfterClose}>
  <p class="fact"><span>Container ID</span><code>{containerId}</code></p>
  {#if status === null}
    <label class="choice">Action
      <Select bind:value={chosen}>
        <option value="" disabled>Choose action</option>
        {#each ACTIONS as action (action.value)}
          <option value={action.value}>{action.label}</option>
        {/each}
      </Select>
    </label>
    {#if chosen === 'STOP' || chosen === 'RESTART'}
      <p class="note">This can interrupt requests to the container.</p>
    {/if}
  {:else}
    <p class="fact"><span>Requested action</span><b>{ACTIONS.find((action) => action.value === chosen)?.label}</b></p>
    <p role="status" class="result">{actionMessage(status)}</p>
    <p class="fact"><span>Action ID</span><code>{status.id}</code></p>
    {#if actionEnded(status)}
      <section aria-label="Current container health">
        <h3>Current container health</h3>
        {#if readingHealth || observation === null}<p role="status">Reading {deviceName}…</p>
        {:else if 'container' in observation}
          <p><b>{HEALTH[observation.container.health]}</b> <span class="note">· {observation.container.status}</span></p>
        {:else if 'missing' in observation}
          <p>The device no longer lists this container ID.</p>
        {:else}<p class="error" role="alert">{observation.problem}</p>{/if}
      </section>
    {/if}
  {/if}
  {#if problem !== ''}<p class="error" role="alert">{problem}</p>{/if}
  {#snippet footer()}
    <FormButton data-autofocus aria-disabled={sending} onclick={onClose}>{status === null ? 'Cancel' : 'Close'}</FormButton>
    {#if status === null}
      <FormButton
        tone={chosen === 'STOP' ? 'danger' : 'primary'}
        busy={sending}
        aria-disabled={chosen === ''}
        onclick={() => void queue()}
      >{chosen === '' ? 'Queue action' : `Queue ${chosen.toLowerCase()}`}</FormButton>
    {:else if problem !== ''}
      <FormButton busy={checking} onclick={() => void read()}>Check status</FormButton>
    {:else if observation !== null && 'problem' in observation}
      <FormButton busy={readingHealth} onclick={() => void readHealth()}>Read health again</FormButton>
    {/if}
  {/snippet}
</Modal>

<style>
  .fact {
    display: grid;
    gap: var(--space-1);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .choice {
    display: grid;
    gap: var(--space-2);
    margin-block-start: var(--space-3);
  }

  p {
    margin-block: var(--space-3) 0;
  }

  .note {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .result { font-weight: var(--weight-medium); }

  section {
    margin-block-start: var(--space-4);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  h3 { margin: 0; font-size: var(--text-sm); }
  section p { margin-block-start: var(--space-1); }

  .error {
    color: var(--status-down);
  }

  code {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
</style>
