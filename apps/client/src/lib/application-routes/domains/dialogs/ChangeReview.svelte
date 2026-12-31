<script lang="ts">
  import Field from '$lib/forms/field/Field.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { HubError } from '$lib/hub/hub';
  import { shownTime } from '../../route';
  import type { DnsChange } from '../api';
  import type { DomainsStore } from '../store.svelte';
  import { changeDone } from './draft';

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
  const provider = $derived(dns.accounts.find((account) => account.id === change.account)?.provider.name ?? 'the provider');
  const open = $derived(change.state === 'WAITING');
  const GO = { CREATE: 'Add this record', REPLACE: 'Change this record', REMOVE: 'Remove this record' } as const;
  const ENDED: Record<DnsChange['state'], string> = {
    WAITING: '',
    EXPIRED: 'The time to approve this change has ended. Nothing changed.',
    WRITING: 'The hub is writing this change now.',
    DONE: 'This change is done.',
    FAILED: 'Nothing changed at the provider.',
    UNKNOWN: 'The provider did not say whether the change arrived.',
  };
  const unsure = $derived(change.state === 'UNKNOWN' || change.state === 'WRITING');

  function settle(next: DnsChange): void {
    latest = next;
    if (next.state !== 'DONE') return;
    dns.note = changeDone(next);
    onclose();
  }

  function refused(error: HubError): void {
    if (error.code === 'VALIDATION' && error.fields.some(({ field }) => field === 'totpCode')) {
      problem = asksCode ? 'Give a new code of your authenticator app.' : '';
      asksCode = true;
      return;
    }
    // Only this sentence of the hub says that no code helps now.
    elsewhere = error.code === 'CONFLICT' && error.message.includes('in a browser');
    problem = error.message;
  }

  async function approve(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (sending || !open) return;
    if (asksCode && !/^\d{6}$/u.test(code)) {
      problem = 'Type the 6 digits of your authenticator app.';
      return;
    }
    sending = true;
    problem = '';
    const given = asksCode ? code : null;
    code = '';
    const answer = await dns.approve(change, given);
    sending = false;
    if (answer.ok) settle(answer.value);
    else refused(answer.error);
  }

  async function look(): Promise<void> {
    sending = true;
    const answer = await dns.look(change.id);
    sending = false;
    if (answer.ok) settle(answer.value);
    else problem = answer.error.message;
  }
</script>

{#snippet record(content: DnsChange['after'], none: string)}
  {#if content === null}<span>{none}</span>
  {:else}<span class="mono">{content.kind} {content.name}<br />{content.value}</span>{/if}
{/snippet}

<form onsubmit={(event) => void approve(event)} novalidate>
  <div class="diff" role="group" aria-label="The change">
    <div><span class="when">Now</span>{@render record(change.before, 'No record for this name')}</div>
    <div class="after"><span class="when">After</span>{@render record(change.after, 'No record')}</div>
  </div>
  <dl>
    <div><dt>Domain</dt><dd>{change.domainName} at {provider}</dd></div>
    {#if change.after && change.after.kind !== 'TXT'}
      <div><dt>Visitors see</dt><dd>{change.after.proxied ? `An address of ${provider}` : 'This address'}</dd></div>
    {/if}
    <div><dt>Asked by</dt><dd>{change.byPerson ? 'A person' : 'A program'}</dd></div>
    {#if open}<div><dt>Open until</dt><dd>{shownTime(change.expiresAt)}</dd></div>{/if}
  </dl>
  {#if open}
    <p>Anima writes exactly this, one time.</p>
  {:else}
    <p role="status">{ENDED[change.state]}{change.fault ? ` ${change.fault}` : ''}</p>
  {/if}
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
    {#if open}<FormButton type="submit" tone={change.action === 'REMOVE' ? 'danger' : 'primary'} busy={sending}>{GO[change.action]}</FormButton>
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
  .mono { font-family: var(--font-mono); }
  dl div { display: flex; justify-content: space-between; gap: var(--space-4); padding-block: var(--space-2); }
  dl div + div { border-block-start: var(--border-thin) solid var(--border-subtle); }
  dd { text-align: end; overflow-wrap: anywhere; }
  a { color: var(--accent); }
  .problem { color: var(--status-down-text); }
  .ends { display: flex; flex-wrap: wrap; justify-content: space-between; gap: var(--space-2); }
</style>
