<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import type { HubError, HubResult } from '$lib/hub/hub';
  import type { Machine, Rollout, UpdateSetting } from '../api';
  import { allowed, nextStepLine, rolloutStateWords, startedBy, stepViews, stoppedLine, summaryLine } from './rollout';

  interface Props {
    rollout: Rollout;
    machines: readonly Machine[];
    /** "Update automatically" and its window, which hold the next step of an automatic rollout (ROL-048, OD-W74). */
    setting: UpdateSetting;
    now: Date;
    pause: (id: string, paused: boolean) => Promise<HubResult<Rollout>>;
    stop: (id: string) => Promise<HubResult<Rollout>>;
    rollBack: (id: string) => Promise<HubResult<Rollout>>;
  }

  const { rollout, machines, setting, now, pause, stop, rollBack }: Props = $props();
  const buttons = $derived(allowed(rollout));
  const steps = $derived(stepViews(rollout, machines));
  const next = $derived(nextStepLine(rollout, now, setting));
  const stopped = $derived(stoppedLine(rollout, machines));
  const ended = $derived(rollout.state === 'FINISHED' || rollout.state === 'ROLLED_BACK');
  let confirming = $state<'stop' | 'roll back' | null>(null);
  let working = $state(false);
  let failure = $state<HubError | null>(null);

  async function change(action: () => Promise<HubResult<Rollout>>): Promise<void> {
    if (working) return;
    working = true;
    failure = null;
    const result = await action();
    working = false;
    if (!result.ok) failure = result.error;
  }
</script>

<section class="rollout" aria-label="Rollout of {rollout.version}">
  <h3>Anima {rollout.version}</h3>
  <p class="line"><span>{rolloutStateWords(rollout.state)}</span> · <span>{startedBy(rollout)}</span></p>
  {#if ended}
    <p class="summary">{summaryLine(rollout, machines)}</p>
  {:else}
    {#if stopped !== null}<p class="stopped">{stopped}</p>{/if}
    {#if next !== null}<p class="next">{next}</p>{/if}
  {/if}
  <ol class="steps">
    {#each steps as step (step.number)}
      <li>
        <p class="step"><strong>Step {step.number}</strong> <span>{step.status}</span></p>
        <ul>
          {#each step.machines as machine (machine.id)}<li><span class="name">{machine.name}</span> <span class="state">{machine.state}</span></li>{/each}
        </ul>
      </li>
    {/each}
  </ol>
  {#if !ended}
    <div class="buttons">
      {#if buttons.pause}<FormButton aria-disabled={working} onclick={() => change(() => pause(rollout.id, true))}>Pause</FormButton>{/if}
      {#if buttons.continues}<FormButton tone="primary" aria-disabled={working} onclick={() => change(() => pause(rollout.id, false))}>Continue</FormButton>{/if}
      {#if buttons.stop}<FormButton aria-disabled={working} onclick={() => { confirming = 'stop'; }}>Stop</FormButton>{/if}
      {#if buttons.rollBack}<FormButton tone="danger" aria-disabled={working} onclick={() => { confirming = 'roll back'; }}>Roll back</FormButton>{/if}
    </div>
  {/if}
  <p class="problem" role="alert">{failure?.message ?? ''}</p>
</section>

<ConfirmModal
  open={confirming === 'stop'}
  title="Stop the rollout?"
  body="No other machine starts its update. The machines that have {rollout.version} keep it."
  confirmLabel="Stop"
  onConfirm={async () => {
    const result = await stop(rollout.id);
    if (result.ok) confirming = null;
    return result;
  }}
  onCancel={() => { confirming = null; }}
/>
<ConfirmModal
  open={confirming === 'roll back'}
  title="Roll back the rollout?"
  body="Each machine that has {rollout.version} goes back to its previous version."
  confirmLabel="Roll back"
  onConfirm={async () => {
    const result = await rollBack(rollout.id);
    if (result.ok) confirming = null;
    return result;
  }}
  onCancel={() => { confirming = null; }}
/>

<style>
  .rollout {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-1);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  h3 {
    margin: 0;
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
  }

  .line,
  .state,
  .step span {
    color: var(--text-secondary);
  }

  /* The sentence stays --text; the bar beside it marks the stop, never colour alone (UI-003). */
  .stopped {
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-down);
  }

  .steps {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding-inline-start: var(--space-5);
    font-size: var(--text-sm);
  }

  .steps ul {
    margin: 0;
    padding-inline-start: var(--space-4);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .problem {
    min-block-size: calc(var(--text-sm) * var(--leading-tight));
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid transparent;
  }

  .problem:not(:empty) {
    border-inline-start-color: var(--status-down);
  }
</style>
