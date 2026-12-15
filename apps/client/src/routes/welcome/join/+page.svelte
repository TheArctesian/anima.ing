<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { loadClientAt } from '$lib/access/navigation';
  import { storeHubAddress } from '$lib/desktop/address';
  import { joinLink, readLink, readPhoneName, type Joined } from '$lib/desktop/link/shell';
  import { clearAccessToken } from '$lib/desktop/token';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { markPendingEnrolment } from '$lib/devices/enrollment/pending-enrolment';
  import { enrollmentCode, takeEnrollmentCode } from '$lib/link/enrollment-code';
  import Icon from '$lib/icons/Icon.svelte';
  import { crossFade } from '$lib/motion/roles/transitions';
  import QrReader from '$lib/qr/QrReader.svelte';
  import { finishJoin, joinHub } from './join';
  import JoinSteps from './JoinSteps.svelte';
  import { waitForHub, type StepId } from './steps';
  import './phone.css';

  /** The invite as pasted: in this field only, never logged; dropped once the hub may have used it (LOG-007, MOB-035). */
  let invite = $state(takeEnrollmentCode() ?? '');
  const fromDevices = untrack(() => invite !== '');
  let busy = $state(false);
  let problem = $state<string | null>(null);
  /** The joined device: its key and link port, which are not secrets. */
  let device = $state<Joined | null>(null);
  let step = $state<StepId>('invite');
  /** The name the hub will list this device by; shown before the join so the owner knows it. */
  let phoneName = $state<string | null>(null);
  let title: HTMLElement | undefined = $state();
  let joining: HTMLElement | undefined = $state();
  let field: HTMLTextAreaElement | undefined = $state();
  let left = false;
  // A shell or browser that cannot read the clipboard shows no Paste button; the field still takes a long-press paste.
  const canPaste = typeof navigator !== 'undefined' && typeof navigator.clipboard?.readText === 'function';

  const after = {
    clearToken: clearAccessToken,
    saveAddress: (origin: string) => {
      storeHubAddress(localStorage, origin);
    },
  };

  onMount(() => {
    title?.focus();
    void readPhoneName().then((name) => {
      if (!left) phoneName = name;
    });
  });

  onDestroy(() => {
    left = true;
  });

  async function pasteInvite(): Promise<void> {
    try {
      invite = (await navigator.clipboard.readText()).trim();
    } catch {
      // The system refused the clipboard: the field takes the paste instead.
    }
    field?.focus();
  }

  function readInvite(text: string): boolean {
    const value = enrollmentCode(text);
    if (value === null) return false;
    invite = value;
    problem = null;
    return true;
  }

  async function join(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy) return;
    busy = true;
    problem = null;
    const sent = invite;
    invite = '';
    step = 'link';
    const outcome = await joinHub(sent, { join: joinLink, ...after });
    if (!outcome.joined) {
      busy = false;
      problem = outcome.message;
      step = 'invite';
      // A refusal before the hub saw the invite leaves it usable: the field gets it back.
      if (outcome.inviteKept) invite = sent;
      return;
    }
    device = outcome.device;
    await tick();
    joining?.focus();
    await afterJoin(outcome.finished.ok ? null : outcome.finished.message);
  }

  /** The steps after the link started: the address is saved (else `saved` says why), then the hub must answer. */
  async function afterJoin(saved: string | null): Promise<void> {
    busy = true;
    problem = saved;
    if (saved === null) {
      step = 'hub';
      problem = await waitForHub({ read: readLink, pause: (ms) => new Promise((done) => setTimeout(done, ms)), stopped: () => left });
      if (problem === null) step = 'sign-in';
    }
    busy = false;
  }

  /** The invite is spent: Retry repeats only the steps after the join. */
  async function retry(): Promise<void> {
    if (busy || device === null) return;
    const finished = await finishJoin(device, after);
    await afterJoin(finished.ok ? null : finished.message);
  }

  async function signInToHub(): Promise<void> {
    if (busy) return;
    busy = true;
    await markPendingEnrolment(sessionStorage).catch(() => undefined);
    if (!left) loadClientAt('/sign-in');
  }
</script>

<svelte:head><title>{device === null ? 'Join with an invite' : 'Joining the hub'} – Anima.ing</title></svelte:head>

<!-- Frame 2 of docs/mockup/mobile/index.html: "Paste invite", then "Joining" with one mark for each step (MOB-033). -->
<div class="stack" data-join>
{#if device === null}
  <form onsubmit={join} novalidate transition:crossFade>
    <h1 tabindex="-1" bind:this={title}>Join with an invite</h1>
    <p class="fine" id="invite-help">Paste the invite from your hub, then sign in to it. Each invite works once and is not kept.</p>
    {#if phoneName !== null}<p class="fine" data-phone-name>The hub will list this device as <b>{phoneName}</b>.</p>{/if}
    {#if fromDevices}<p class="fine">Joining replaces this device’s existing link, if it has one.</p>{/if}
    <label class="unseen" for="invite">Invite</label>
    <!-- Paste sits inside the field, at its end, as the one helper the field needs. -->
    <div class="field" class:pastes={canPaste}>
      <textarea
        id="invite"
        rows="2"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
        placeholder="anima-invite…"
        aria-describedby="invite-help invite-problem"
        aria-invalid={problem === null ? undefined : 'true'}
        bind:value={invite}
        bind:this={field}
      ></textarea>
      {#if canPaste}<span class="paste"><FormButton tone="ghost" icon="carbon:paste" onclick={() => void pasteInvite()}>Paste</FormButton></span>{/if}
    </div>
    <p id="invite-problem" class="problem" role="alert">{problem ?? ''}</p>
    <FormButton type="submit" tone="primary" size="lg" fill {busy}>Join hub</FormButton>
    <div class="scan"><QrReader onread={readInvite} label="Scan QR code" /></div>
    <a class="back" href={resolve(fromDevices ? '/devices' : '/welcome')}><Icon name="carbon:chevron-left" size="sm" />Back</a>
  </form>
{:else}
  <div class="joining" transition:crossFade>
    <h1 tabindex="-1" bind:this={joining}>{step === 'sign-in' && !problem ? 'Connected to the hub' : 'Joining the hub'}</h1>
    <JoinSteps current={step} failed={problem !== null} notes={{ link: `Key ${device.fingerprint}` }} />
    <p class="problem" role="alert">{problem ?? ''}</p>
    <div class="end">
      {#if problem !== null}
        <FormButton tone="primary" size="lg" {busy} onclick={() => void retry()}>Retry</FormButton>
      {:else if step === 'sign-in'}
        <FormButton tone="primary" size="lg" {busy} onclick={() => void signInToHub()}>Sign in</FormButton>
      {:else}
        <FormButton tone="ghost" size="lg" onclick={() => void goto(resolve('/welcome'))}>Cancel</FormButton>
      {/if}
    </div>
  </div>
{/if}
</div>

<style>
  .stack {
    display: grid;
  }

  form,
  .joining {
    grid-area: 1 / 1;
    display: grid;
    gap: calc(var(--space-2) + var(--border-focus));
    align-content: start;
  }

  form h1,
  .joining h1 {
    margin: 0;
  }

  .back {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    justify-self: center;
    min-block-size: var(--target-min-touch);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    text-decoration: none;
  }

  .back:hover {
    color: var(--text);
  }

  .unseen {
    position: absolute;
    inline-size: var(--border-thin);
    block-size: var(--border-thin);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .field {
    position: relative;
  }

  .paste {
    position: absolute;
    inset-block-start: var(--space-1);
    inset-inline-end: var(--space-1);
  }

  /* The scan button takes the column's width, as Join does above it. */
  .scan {
    display: grid;
  }

  .scan > :global(button) {
    inline-size: 100%;
    min-block-size: var(--control-lg);
    border-color: var(--border-strong);
    background: transparent;
  }

  p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  .fine {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  /* 16 px machine text: iOS does not zoom a field at that size (MOB-012). */
  textarea {
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text);
    font-family: var(--font-mono);
    font-size: var(--text-lg);
    word-break: break-all;
    resize: none;
  }

  .pastes textarea {
    padding-inline-end: calc(var(--space-16) * 1.5);
  }

  textarea:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  textarea[aria-invalid='true'] {
    border-color: var(--status-down);
  }

  .problem {
    min-block-size: calc(var(--text-sm) * var(--leading-normal));
    font-size: var(--text-sm);
  }

  form .problem:empty {
    position: absolute;
  }

  .problem:not(:empty) {
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-down);
  }

  .end {
    display: grid;
  }

  @media (max-height: 30rem) {
    form {
      gap: var(--space-2);
    }

    form h1 {
      margin-block: 0;
    }

    textarea {
      block-size: clamp(var(--space-12), 17svh, calc(var(--space-16) + var(--space-4)));
      resize: none;
    }
  }

  /* On a phone the button of the joining view sits low, under the thumb (frame 2). */
  @media (max-width: 767.98px) {
    .end {
      position: fixed;
      inset-inline: var(--space-4);
      inset-block-end: calc(var(--safe-block-end) + var(--space-3));
    }
  }

  :is(textarea, a, h1):focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
