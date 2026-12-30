<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import { useHub } from '$lib/hub/context';
  import type { CommandLineSessionsQuery } from '$lib/hub/generated/graphql';
  import { deviceSignInApi } from './api';

  const api = deviceSignInApi(useHub());
  let sessions = $state<CommandLineSessionsQuery['commandLineSessions']>([]);
  let offset = $state(0);
  let message = $state('');
  let busy = $state(false);
  let selected = $state<CommandLineSessionsQuery['commandLineSessions'][number] | null>(null);

  let keyboard = $state(false);
  let keyboardReturn = $state<string>();

  // Dismissal can use a different input than the one that opened the dialog.
  $effect(() => {
    if (selected === null && keyboardReturn === undefined) return;
    const pointer = () => { keyboard = false; keyboardReturn = undefined; };
    const key = () => { if (selected !== null) keyboard = true; };
    document.addEventListener('pointerdown', pointer, true);
    document.addEventListener('keydown', key, true);
    return () => {
      document.removeEventListener('pointerdown', pointer, true);
      document.removeEventListener('keydown', key, true);
    };
  });

  function cancelRevoke() {
    keyboardReturn = keyboard ? selected?.id : undefined;
    selected = null;
  }

  async function load(next = offset) {
    busy = true;
    const result = await api.sessions(next);
    busy = false;
    if (!result.ok) { message = result.error.message; return; }
    message = '';
    sessions = result.value;
    offset = next;
  }

  async function revoke() {
    if (selected === null) throw new Error('No session selected');
    const result = await api.revoke(selected.id);
    if (result.ok) { selected = null; await load(); }
    return result;
  }

  $effect(() => { void load(0); });
</script>

<section class="sessions" aria-labelledby="sessions-title">
  <div class="head">
    <h2 id="sessions-title">Signed-in command lines</h2>
    <FormButton tabindex={0} tone="ghost" icon="carbon:renew" label="Refresh" {busy} onclick={() => load()} />
  </div>
  <p class="about">Each stays signed in until you revoke it. Revoking does not remove the computer's daemon or stop its hosted applications.</p>
  {#if message !== ''}<p class="message" role="status">{message}</p>{/if}
  <ul>
    {#each sessions as session (session.id)}
      <li>
        <div class="text">
          <strong>{session.computer}{#if session.current}<span class="current">This session</span>{/if}</strong>
          <span class="facts">
            {session.linked ? 'Linked to the app' : 'Remote, no expiry'} · Approved {new Date(session.createdAt).toLocaleDateString()} · Last used {session.lastUsedAt ? new Date(session.lastUsedAt).toLocaleDateString() : 'never'}
          </span>
        </div>
        <FormButton
          tabindex={0}
          tone="ghost"
          aria-label="Revoke {session.computer}"
          data-confirm-keyboard={keyboardReturn === session.id ? '' : undefined}
          onblur={() => { if (keyboardReturn === session.id) keyboardReturn = undefined; }}
          onclick={(event) => { keyboard = event.detail === 0; selected = session; }}
        >Revoke</FormButton>
      </li>
    {:else}
      {#if !busy}<li class="empty">No command lines are signed in.</li>{/if}
    {/each}
  </ul>
  {#if offset > 0 || sessions.length >= 100}
    <div class="pages">
      <FormButton tabindex={0} tone="ghost" aria-disabled={busy || offset === 0} onclick={() => load(Math.max(0, offset - 100))}>Previous</FormButton>
      <FormButton tabindex={0} tone="ghost" aria-disabled={busy || sessions.length < 100} onclick={() => load(offset + 100)}>Next</FormButton>
    </div>
  {/if}
</section>

{#if selected !== null}
  <ConfirmModal open solid {keyboard} title="Revoke command-line access?" body={`The command line on ${selected.computer} will need to sign in again. Its enrolled daemon and hosted applications will keep running.`} confirmLabel="Revoke" onConfirm={revoke} onCancel={cancelRevoke} />
{/if}

<style>
  .sessions {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  h2 {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
  }

  .about,
  .message {
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }

  /* Rows as in Settings: the name over one line of facts, Revoke at the end. */
  ul {
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-1);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  strong {
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }

  .current {
    margin-inline-start: var(--space-2);
    color: var(--accent);
    font-size: var(--text-sm);
    font-weight: var(--weight-regular);
  }

  .facts {
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }

  .empty {
    display: block;
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }

  .pages {
    display: flex;
    justify-content: end;
    gap: var(--space-2);
  }
</style>
