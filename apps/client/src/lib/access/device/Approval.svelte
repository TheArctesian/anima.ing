<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import type { CommandLineSignInDetailsMutation } from '$lib/hub/generated/graphql';
  import { deviceSignInApi } from './api';

  const hub = useHub();
  const api = deviceSignInApi(hub);
  let code = $state('');
  let details = $state<CommandLineSignInDetailsMutation['commandLineSignIn']>(null);
  let busy = $state(false);
  let message = $state('');
  let finished = $state(false);

  async function check(event: SubmitEvent) {
    event.preventDefault();
    if (busy || code.trim().length < 8) return;
    busy = true;
    message = '';
    const result = await api.details(code);
    busy = false;
    if (!result.ok) { message = result.error.message; return; }
    details = result.value;
    if (details === null) message = 'This code is incorrect or has expired. Check the terminal and try again.';
  }

  async function decide(approve: boolean) {
    busy = true;
    const result = await api.approve(code, approve);
    busy = false;
    if (!result.ok) { message = result.error.message; return; }
    if (!result.value) { details = null; message = 'This code is no longer available. Start sign-in again in the terminal.'; return; }
    finished = true;
    code = '';
    message = approve ? 'Approved. Return to the terminal to finish signing in.' : 'Denied. This computer was not signed in.';
  }
</script>

<section class="approval" aria-labelledby="approval-title">
  <h2 id="approval-title">Approve a sign-in</h2>
  <p class="about">Enter the code the terminal shows. The computer then signs in to {hub.address.origin} as you.</p>
  {#if !finished && details === null}
    <form onsubmit={check}>
      <label class="unseen" for="device-code">Code shown in the terminal</label>
      <input id="device-code" bind:value={code} placeholder="BCDF-GHJK" autocomplete="one-time-code" autocapitalize="characters" spellcheck="false" maxlength="9" required readonly={busy} aria-busy={busy} />
      <FormButton tabindex={0} type="submit" tone="primary" aria-disabled={busy || code.trim().length < 8}>{busy ? 'Checking…' : 'Continue'}</FormButton>
    </form>
  {:else if !finished && details !== null}
    <dl>
      <div><dt>Computer</dt><dd>{details.computer}</dd></div>
      <div><dt>From</dt><dd class="mono">{details.address}</dd></div>
      <div><dt>Asked</dt><dd>{new Date(details.createdAt).toLocaleString()}</dd></div>
      <div><dt>Code expires</dt><dd>{new Date(details.expiresAt).toLocaleString()}</dd></div>
    </dl>
    <p class="warning">
      <strong>Approve only a sign-in you started.</strong> This computer can act as you on this hub, and so can the programs and
      agents that run as its user, until you revoke it.
    </p>
    <div class="actions">
      <FormButton tabindex={0} tone="ghost" aria-disabled={busy} onclick={() => decide(false)}>Deny</FormButton>
      <FormButton tabindex={0} tone="primary" aria-disabled={busy} onclick={() => decide(true)}>Approve</FormButton>
    </div>
  {/if}
  <p class="message" role="status">{message}</p>
</section>

<style>
  .approval {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  h2 {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
  }

  .about {
    color: var(--text-tertiary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  /* The code and its button on one line. */
  form {
    display: flex;
    gap: var(--space-2);
  }

  input {
    flex: 1;
    min-inline-size: 0;
    box-sizing: border-box;
    block-size: var(--control-md);
    padding: 0 var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text);
    font-family: var(--font-mono);
    letter-spacing: var(--tracking-small);
    text-transform: uppercase;
  }

  input:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .unseen {
    position: absolute;
    inline-size: var(--border-thin);
    block-size: var(--border-thin);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  dl {
    display: grid;
    gap: var(--space-1);
    margin: 0;
    font-size: var(--text-sm);
  }

  dl > div {
    display: grid;
    grid-template-columns: calc(var(--space-16) * 1.5) minmax(0, 1fr);
    gap: var(--space-3);
  }

  dt {
    color: var(--text-tertiary);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .mono {
    font-family: var(--font-mono);
  }

  /* The one thing to read before Approve: a bar beside it, not colour alone (UI-003). */
  .warning {
    padding-inline-start: var(--space-3);
    border-inline-start: var(--border-focus) solid var(--status-warning);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .warning strong {
    color: var(--text);
    font-weight: var(--weight-medium);
  }

  .actions {
    display: flex;
    justify-content: end;
    gap: var(--space-2);
  }

  .message {
    min-block-size: calc(var(--text-sm) * var(--leading-normal));
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
