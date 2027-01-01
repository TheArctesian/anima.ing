<script lang="ts">
  import { untrack } from 'svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { HubError } from '$lib/hub/hub';
  import { shownTime } from '../../route';
  import type { DnsChange } from '../api';
  import type { DomainsStore } from '../store.svelte';
  import { changeDone } from './draft';
  import { askedBy, changedParts, contentWay, outcome } from './review';

  interface Props {
    dns: DomainsStore;
    change: DnsChange;
    /** The address of the hub, for the approval in a browser. */
    origin: string;
    onclose: () => void;
  }

  /** The exact change that a person approves. A browser needs no code; the app shows the field when the hub asks for one. */
  const { dns, change: asked, origin, onclose }: Props = $props();
  let latest = $state.raw<DnsChange | null>(null);
  const change = $derived(latest ?? asked);
  let code = $state('');
  let asksCode = $state(false);
  let elsewhere = $state(false);
  let problem = $state('');
  let sending = $state(false);
  /** Nobody said what became of the approval. */
  let lost = $state(false);
  const account = $derived(dns.accounts.find((each) => each.id === change.account));
  const provider = $derived(account?.provider.name ?? 'the provider');
  /** Which of two accounts or two equal domains gets the record is known only after they are read. */
  const reading = $derived(dns.reading || dns.status === 'idle');
  const nowhere = $derived(!reading && account === undefined);
  const here = $derived(dns.preparedHere(change.id));
  const parts = $derived(changedParts(change));
  /** With each other refusal the write can be done or on its way. */
  const CERTAIN: readonly HubError['code'][] = ['UNAUTHENTICATED', 'FORBIDDEN', 'NOT_FOUND', 'VALIDATION', 'unserved'];
  const open = $derived(change.state === 'WAITING' && !lost);
  const GO = { CREATE: 'Add this record', REPLACE: 'Change this record', REMOVE: 'Remove this record' } as const;
  const unsure = $derived(lost || change.state === 'UNKNOWN' || change.state === 'WRITING');

  /** The person can close the review while the hub writes; the result then goes to the page. */
  const opened = untrack(() => dns.dialog);
  const shown = () => dns.dialog === opened;
  const subject = () => change.after?.name ?? change.before?.name ?? change.domainName;

  function settle(next: DnsChange): void {
    latest = next;
    lost = false;
    if (next.state === 'DONE') dns.note = changeDone(next);
    else if (!shown()) dns.note = `${subject()}: ${outcome(next)}`;
    if (next.state === 'DONE' && shown()) onclose();
  }

  function say(problemNow: string): void {
    problem = problemNow;
    if (!shown()) dns.note = `${subject()}: ${problemNow}`;
  }

  async function refused(error: HubError): Promise<void> {
    if (error.code === 'VALIDATION' && error.fields.some(({ field }) => field === 'totpCode')) {
      if (asksCode || !shown()) say(shown() ? 'Give a new code of your authenticator app.' : 'The hub asks for a code. Open the change again.');
      asksCode = true;
      return;
    }
    // Only this sentence of the hub says that no code helps now.
    elsewhere = error.code === 'CONFLICT' && error.message.includes('in a browser');
    if (elsewhere || CERTAIN.includes(error.code)) {
      say(error.message);
      return;
    }
    const now = await dns.look(change.id);
    if (now.ok) settle(now.value);
    const waits = now.ok && now.value.state === 'WAITING';
    if (waits && error.code === 'CONFLICT') say(error.message);
    else if (waits || !now.ok) {
      lost = true;
      say(`${error.message} Your approval can still arrive: look again.`);
    }
  }

  async function approve(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (sending || reading || nowhere || !open) return;
    if (asksCode && !/^\d{6}$/u.test(code)) {
      problem = 'Type the 6 digits of your authenticator app.';
      return;
    }
    sending = true;
    problem = '';
    const given = asksCode ? code : null;
    code = '';
    const answer = await dns.approve(change, given);
    if (answer.ok) settle(answer.value);
    else await refused(answer.error);
    sending = false;
  }

  async function look(): Promise<void> {
    sending = true;
    const answer = await dns.look(change.id);
    sending = false;
    problem = answer.ok ? '' : answer.error.message;
    if (answer.ok) settle(answer.value);
  }
</script>

{#snippet record(content: DnsChange['after'], none: string)}
  {#if content === null}<span>{none}</span>
  {:else}<span><span class="mono">{content.kind} {content.name}<br />{content.value}</span><small>{contentWay(content, provider)}</small></span>{/if}
{/snippet}

<form onsubmit={(event) => void approve(event)} novalidate>
  <div class="diff" role="group" aria-label="The change">
    <div><span class="when">Now</span>{@render record(change.before, 'No record is replaced')}</div>
    <div class="after"><span class="when">After</span>{@render record(change.after, 'The record is gone')}</div>
  </div>
  <dl>
    <div><dt>Domain</dt><dd>{[`${change.domainName} at ${provider}`, ...dns.whichOne(change)].join(', ')}</dd></div>
    {#if parts !== ''}<div><dt>Changes</dt><dd>{parts}</dd></div>{/if}
    <div><dt>Asked by</dt><dd>{askedBy(change, here)}</dd></div>
    {#if open}<div><dt>Open until</dt><dd>{shownTime(change.expiresAt)}</dd></div>{/if}
  </dl>
  {#if open}
    <p>
      {change.action === 'REMOVE' ? 'Anima removes exactly this record, one time.' : 'Anima writes exactly this, one time, with its name in the comment of the record.'}
      {#if !here}Approve it only if you asked for it.{/if}
    </p>
  {:else if !lost}
    <p role="status">{outcome(change)}</p>
  {/if}
  {#if open && dns.faults[change.account] !== undefined}<p>The page cannot read the domains of this account now.</p>{/if}
  {#if open && nowhere}<p class="problem" role="alert">The page cannot read the account of this change, so nobody can approve it here now.</p>{/if}
  {#if asksCode && open && !elsewhere}
    <Field label="Authenticator code" error={problem}>
      {#snippet children(link)}<Input {...link} mono inputmode="numeric" autocomplete="one-time-code" maxlength={6} bind:value={code} disabled={sending} />{/snippet}
    </Field>
  {:else if problem !== ''}
    <p class="problem" role="alert">{problem}</p>
  {/if}
  {#if elsewhere}
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- this page on the address of the hub, outside the app -->
    <p><a href="{origin}/hosting/routes?change={encodeURIComponent(change.id)}" target="_blank" rel="noopener noreferrer">Approve in a browser</a></p>
  {/if}
  <div class="ends">
    <FormButton onclick={onclose} disabled={sending}>{open ? 'Cancel' : 'Close'}</FormButton>
    {#if open && nowhere}<FormButton tone="primary" onclick={() => void dns.load()}>Read again</FormButton>
    {:else if open}<FormButton type="submit" tone={change.action === 'REMOVE' ? 'danger' : 'primary'} busy={sending || reading}>{GO[change.action]}</FormButton>
    {:else if unsure}<FormButton tone="primary" busy={sending} onclick={() => void look()}>Look again</FormButton>{/if}
  </div>
</form>

<style>
  form { display: grid; gap: var(--space-4); font-size: var(--text-sm); }
  p, dl, dd { margin: 0; }
  p, dt, .when { color: var(--text-secondary); }
  .diff { overflow: hidden; border-radius: var(--radius-control); }

  .diff > div {
    display: grid;
    grid-template-columns: var(--space-12) minmax(0, 1fr);
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    background: var(--surface-sunken);
    overflow-wrap: anywhere;
  }

  .diff > .after { background: var(--accent-tint); }
  .mono { font-family: var(--font-mono); white-space: pre-wrap; }
  small { display: block; margin-block-start: var(--space-1); color: var(--text-secondary); font-size: var(--text-sm); }
  :is(.mono, dd) { unicode-bidi: isolate; }
  dl div { display: flex; justify-content: space-between; gap: var(--space-4); padding-block: var(--space-2); }
  dl div + div { border-block-start: var(--border-thin) solid var(--border-subtle); }
  dd { text-align: end; overflow-wrap: anywhere; }
  a { color: var(--accent); }
  .problem { color: var(--status-down-text); }
  .ends { display: flex; flex-wrap: wrap; justify-content: space-between; gap: var(--space-2); }
</style>
