<script lang="ts">
  import { onMount } from 'svelte';
  import { resolve } from '$app/paths';
  import { loadClientAt } from '$lib/access/navigation';
  import FormButton from '$lib/forms/FormButton.svelte';
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import type { HostedParts } from '$lib/hosted/choose';
  import Icon from '$lib/icons/Icon.svelte';
  import { crossFade } from '$lib/motion/roles/transitions';
  import { isMobile } from '$lib/platform/mobile';
  import { capabilities } from '$lib/platform/platform';
  import { FIRST, nextStep, stepText, type HostedEvent, type HostedStep } from './hosted';
  import { runStep } from './run';
  import './phone.css';

  interface Props {
    /** The cloud and the join: the stub, or the stand-in for tests and `VITE_ANIMA_HOSTED=stand-in`. */
    parts: HostedParts;
    /** Opens the device list once the hub is joined; it offers "Add this computer" itself (R-060). */
    ondone?: () => void;
    /** Waits between polls; tests pass their own (CQ-021). */
    wait?: (ms: number) => Promise<void>;
  }

  const { parts, ondone = () => loadClientAt('/devices'), wait = (ms) => new Promise((done) => setTimeout(done, ms)) }: Props = $props();

  let step = $state<HostedStep>(FIRST);
  let gone = false;
  /** Each run of a step has a number; the answer of an older run is dropped. */
  let turn = 0;
  const text = $derived(stepText(step, isMobile(navigator) ? 'this device' : 'this computer', capabilities().accountSession));
  const canLeave = $derived(step.kind === 'start' || step.kind === 'waiting' || step.kind === 'failed');

  onMount(() => {
    void run(step);
    return () => {
      gone = true;
    };
  });

  function go(event: HostedEvent): void {
    step = nextStep(step, event);
    if (step.kind === 'done') ondone();
    else void run(step);
  }

  async function run(current: HostedStep): Promise<void> {
    turn += 1;
    const mine = turn;
    // A page that has gone stops polling: its wait never ends.
    const event = await runStep(current, parts, (ms) => (gone ? new Promise<void>(() => undefined) : wait(ms)));
    if (event !== null && mine === turn && !gone) go(event);
  }

  async function reopen(): Promise<void> {
    if (step.kind !== 'waiting') return;
    const opened = await parts.account.openPage(step.code.page);
    step = nextStep(step, { kind: 'opened', opened: opened.ok });
  }

  function act(): void {
    if (step.kind === 'waiting') void reopen();
    else if (step.kind === 'failed') go({ kind: 'retry' });
  }

  /** Each step's heading takes focus when the step shows (NAV-005). */
  function focused(node: HTMLElement): void {
    node.focus();
  }
</script>

<!--
  One step at a time in the first run's centred column; the steps cross-fade in one cell (MOT-008). A failed step shows
  its mark above the heading and its one way on as the filled button; nothing else on the screen competes with it.
-->
<div class="steps" data-hosted>
  {#key step.kind}
    <div class="step" class:failed={step.kind === 'failed'} transition:crossFade>
      <h1 tabindex="-1" {@attach focused}>
        {#if step.kind === 'failed'}<span class="mark" aria-hidden="true"><Icon name="carbon:warning-alt" /></span>{/if}{text.title}
      </h1>
      <p class="line" role={step.kind === 'failed' ? 'alert' : 'status'}>{text.line}</p>
      {#if step.kind === 'waiting'}
        <dl class="verification">
          <dt>Verification code</dt>
          <dd class="code">{step.code.code}</dd>
        </dl>
        <div class="main">
          <FormButton tone="primary" size="lg" fill onclick={act}>{text.action}</FormButton>
        </div>
        <details class="sign-in-link" open={!step.opened}>
          <summary>Use the sign-in link instead</summary>
          <CopyText label="Sign-in URL" text={step.code.page} buttonLabel="Copy link" />
        </details>
      {:else if step.kind === 'failed' && text.action !== null}
        <div class="main">
          <FormButton tone="primary" size="lg" fill onclick={act}>{text.action}</FormButton>
        </div>
      {/if}
      {#if canLeave}
        <a class="back" href={resolve('/welcome')}><Icon name="carbon:chevron-left" size="sm" />Back</a>
      {/if}
    </div>
  {/key}
</div>

<style>
  .steps {
    display: grid;
  }

  .step {
    grid-area: 1 / 1;
    display: grid;
    gap: var(--space-3);
    align-content: start;
    justify-items: center;
  }

  .step > * {
    inline-size: 100%;
  }

  h1 {
    margin: 0;
    font-weight: var(--weight-medium);
  }

  /* The heading announces the new step. The interactive controls show the keyboard focus ring. */
  h1:focus {
    outline: none;
  }

  p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  .line {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  /* A failed step's mark: the warning icon beside its heading, a shape as well as a colour (UI-003). */
  .mark {
    display: inline-flex;
    margin-inline-end: var(--space-2);
    vertical-align: -0.1em;
    color: var(--status-down);
  }

  /* The code is the thing to compare, so it stands alone in large monospace with no box around it. */
  .verification {
    display: grid;
    gap: var(--space-1);
    margin: var(--space-2) 0;
  }

  .verification dt {
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }

  .code {
    margin: 0;
    font-family: var(--font-mono);
    font-size: var(--text-display);
    line-height: var(--leading-tight);
    letter-spacing: var(--tracking-label);
    overflow-wrap: anywhere;
    user-select: all;
  }

  .main {
    display: grid;
    margin-block-start: var(--space-2);
  }

  .sign-in-link summary {
    inline-size: fit-content;
    margin-inline: auto;
    padding-block: var(--space-2);
    border-radius: var(--radius-sm);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    cursor: pointer;
  }

  .sign-in-link summary:hover {
    color: var(--text);
  }

  .sign-in-link[open] summary {
    margin-block-end: var(--space-2);
  }

  .back {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    justify-content: center;
    inline-size: auto;
    min-block-size: var(--target-min-touch);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    text-decoration: none;
  }

  .back:hover {
    color: var(--text);
  }

  :is(a, summary):focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
