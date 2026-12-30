<script lang="ts">
  import DomainStages from '$lib/hosting/domains/DomainStages.svelte';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import MarkdownLink from '$lib/agent-threads/view/markdown/MarkdownLink.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { readDomains, reviewAddress, type Domain } from '$lib/hosting/domains/api';
  import { useHub } from '$lib/hub/context';
  import { capabilities } from '$lib/platform/platform';
  import Notice from '$lib/states/Notice.svelte';

  const hub = useHub();
  const api = readDomains(hub);
  const inApp = capabilities().keyStore;
  const id = $derived(page.params.request ?? '');
  let request = $state<Domain | null>(null);
  let zone = $state('');
  let loading = $state(true);
  let busy = $state(false);
  let problem = $state('');
  const browserReview = $derived(request === null ? null : reviewAddress(hub.address.origin, request.reviewPath, request.id));
  const locksZone = $derived(request?.proposedZone != null);

  async function read(requestId: string, signal: AbortSignal): Promise<void> {
    const answer = await api.status(requestId);
    if (signal.aborted) return;
    loading = false;
    if (answer.ok) {
      request = answer.value.hostingDomainStatus;
      zone = request?.proposedZone ?? '';
    } else {
      problem = answer.error.message;
    }
  }

  $effect(() => {
    const abort = new AbortController();
    request = null;
    problem = '';
    loading = true;
    busy = false;
    void read(id, abort.signal);
    return () => abort.abort();
  });

  async function select(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || request === null || inApp || zone.trim() === '') return;
    const current = request.id;
    busy = true;
    problem = '';
    const answer = await api.select(current, zone);
    if (current !== id) return;
    busy = false;
    if (answer.ok) request = answer.value.selectHostingDomainZone;
    else problem = answer.error.message;
  }
</script>

<section class="review" aria-label="Domain connection review">
  <a href={resolve('/hosting/routes/domain')}>Back to Connect a domain</a>
  <DomainStages current="DNS zone" />
  <h2>Review manual domain</h2>
  {#if loading}
    <p role="status">Reading the connection request…</p>
  {:else if request === null}
    {#if problem === ''}<p>No domain connection request is available here.</p>{/if}
  {:else if request.state === 'PENDING_DNS_PROOF'}
    <h3>{request.zone}</h3>
    <Notice tone="warning" title="Waiting for DNS proof" line="Manual DNS zone selected. The Hub has yet to verify ownership." />
    <a href={resolve('/hosting/routes/domain/[request]/ingress', { request: request.id })}>Configure ingress</a>
  {:else if request.state === 'EXPIRED' || request.state === 'REQUESTER_UNAVAILABLE'}
    <p role="status">{request.state === 'EXPIRED' ? 'This connection request expired.' : 'The requester is no longer authorized.'} Prepare a new request to continue.</p>
  {:else if inApp}
    <p>Confirm the exact zone in the signed-in Hub browser.</p>
    {#if browserReview !== null}<MarkdownLink text="Review in browser" href={browserReview} />{/if}
  {:else}
    <p>Confirm the exact zone for this request. It will await DNS proof after selection.</p>
    <form onsubmit={select}>
      <Field label="DNS zone">
        {#snippet children(link)}<Input {...link} mono bind:value={zone} readonly={locksZone} required maxlength={253} autocapitalize="none" spellcheck="false" />{/snippet}
      </Field>
      <FormButton type="submit" tone="primary" {busy}>Confirm manual zone</FormButton>
    </form>
  {/if}
  {#if problem !== ''}<p role="alert">{problem}</p>{/if}
</section>

<style>
  .review, form {
    display: grid;
    justify-items: start;
    gap: var(--space-3);
  }
  .review { max-inline-size: 52rem; gap: var(--space-4); }
  form {
    box-sizing: border-box;
    inline-size: 100%;
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    padding: var(--space-5);
  }
  form :global(.field) { min-inline-size: 0; inline-size: min(100%, 28rem); }
  h2, h3, p { margin: 0; }
  h2 { font-size: var(--text-lg); }
  h3 { font-size: var(--text-md); }
  p { font-size: var(--text-sm); }
  p { color: var(--text-secondary); }
  a { color: var(--accent); text-underline-offset: 0.15em; }
  h3 { font-family: var(--font-mono); overflow-wrap: anywhere; }
</style>
