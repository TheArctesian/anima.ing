<script lang="ts">
  import DomainStages from '$lib/hosting/domains/DomainStages.svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import MarkdownLink from '$lib/agent-threads/view/markdown/MarkdownLink.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import { capabilities } from '$lib/platform/platform';
  import Notice from '$lib/states/Notice.svelte';
  import { guidance, ingressAddress, ingressApi, type Ingress, type IngressProposal } from './api';

  const { connection, request = null }: { connection: string; request?: string | null } = $props();
  const hub = useHub();
  const api = ingressApi(hub);
  const inApp = capabilities().keyStore;
  let found = $state<Ingress | null>(null);
  let proposal = $state<IngressProposal | null>(null);
  let failure = $state('');
  let busy = $state(false);
  let uncertain = $state(false);
  let loading = $state(true);
  const review = $derived(proposal === null ? null : ingressAddress(hub.address.origin, proposal));

  async function load(connectionId: string, requestId: string | null, signal: AbortSignal): Promise<void> {
    const answer = await api.inspect(connectionId, requestId);
    if (signal.aborted) return;
    loading = false;
    if (answer.ok) {
      found = answer.value.hostingDomainIngress;
      const candidate = found?.proposal;
      if (found && (found.connectionId !== connectionId || (candidate && (candidate.id !== requestId || candidate.connectionId !== connectionId)))) {
        found = null;
        failure = 'The Hub returned guidance for a different review.';
      } else proposal = candidate ?? null;
    } else {
      failure = answer.error.message;
    }
  }

  $effect(() => {
    const abort = new AbortController();
    found = null;
    proposal = null;
    failure = '';
    loading = true;
    uncertain = false;
    busy = false;
    void load(connection, request, abort.signal);
    return () => abort.abort();
  });

  async function prepare(): Promise<void> {
    if (busy || found === null) return;
    const id = connection;
    busy = true;
    failure = '';
    const answer = await api.prepare(id, found.current?.revision ?? null);
    if (connection !== id) return;
    busy = false;
    if (!answer.ok) {
      failure = answer.error.message;
      return;
    }
    const created = answer.value.prepareHostingDomainIngress;
    if (ingressAddress(hub.address.origin, created) === null) {
      failure = 'The Hub did not return a valid ingress review address.';
    } else if (inApp) {
      proposal = created;
    } else {
      await goto(resolve('/hosting/routes/domain/[request]/ingress/[proposal]', { request: id, proposal: created.id }));
    }
  }

  function matches(reviewed: IngressProposal, result: IngressProposal): boolean {
    return result.connectionId === reviewed.connectionId && result.id === reviewed.id
      && result.digest === reviewed.digest && result.expectedRevision === reviewed.expectedRevision
      && result.zone === reviewed.zone && result.record?.kind === reviewed.record?.kind && result.record?.value === reviewed.record?.value;
  }

  async function select(): Promise<void> {
    if (busy || proposal === null || inApp) return;
    const reviewed = proposal;
    busy = true;
    failure = '';
    const answer = uncertain ? await api.inspect(connection, request) : await api.select(reviewed);
    if (proposal !== reviewed) return;
    busy = false;
    if (!answer.ok) {
      failure = answer.error.message;
      return;
    }
    const value = answer.value;
    const result = 'hostingDomainIngress' in value
      ? value.hostingDomainIngress?.connectionId === connection ? value.hostingDomainIngress.proposal : null
      : value.selectHostingDomainIngress;
    if (!result || !matches(reviewed, result) || (!uncertain && result.state !== 'SELECTED')) {
      uncertain = true;
      failure = 'The Hub could not confirm this selection. Read the proposal again to check its status.';
      return;
    }
    uncertain = false;
    proposal = result;
  }
</script>

<section class="ingress" aria-label="Manual ingress guidance">
  <a href={request === null ? resolve('/hosting/routes/domain/[request]', { request: connection }) : resolve('/hosting/routes/domain/[request]/ingress', { request: connection })}>
    {request === null ? 'Back to domain' : 'Back to ingress'}
  </a>
  <DomainStages current="Ingress" />
  <h2>{request === null ? 'Domain ingress' : 'Review manual ingress'}</h2>
  {#if loading}
    <p role="status">Reading ingress guidance…</p>
  {:else if found === null}
    {#if failure === ''}<p>No selected domain connection is available here.</p>{/if}
  {:else}
    <p class="zone">{found.zone}</p>
    <p>Review where DNS should point. Confirming guidance does not publish records or start serving traffic.</p>
    {#if request === null}
      {#if found.current !== null}
        <dl class="facts">
          <div><dt>Selected mode</dt><dd>Manual DNS</dd></div>
          <div><dt>{found.current.guidanceState === 'PREVIOUS' ? 'Previous DNS guidance' : 'DNS guidance'}</dt><dd>{guidance(found.current.record)}</dd></div>
        </dl>
        {#if found.current.guidanceState === 'PREVIOUS'}
          <Notice tone="warning" title="Previous guidance" line="The Hub configuration changed. Review new guidance before adding a record." />
        {:else}
          <a href={resolve('/hosting/routes/domain/[request]/ingress/preview', { request: connection })}>Preview wildcard DNS</a>
        {/if}
      {/if}
      <div class="new-proposal">
        <FormButton tone="primary" {busy} onclick={() => void prepare()}>{found.current === null ? 'Prepare manual ingress' : 'Review replacement guidance'}</FormButton>
        {#if inApp && review !== null}<MarkdownLink text="Review in browser" href={review} />{/if}
      </div>
      <dl class="facts modes">
        {#each found.modes.filter((mode) => mode.mode !== 'MANUAL_DNS') as mode (mode.mode)}
          <div>
            <dt>{mode.mode === 'PUBLIC_ORIGIN' ? 'Public origin' : 'Cloudflare Tunnel'}</dt>
            <dd>{mode.reason === 'PUBLIC_PROBE_REVIEW_REQUIRED' ? 'Verification review pending' : mode.reason === 'PROVIDER_SCOPE_REVIEW_REQUIRED' ? 'Provider scope review pending' : 'Unavailable'}</dd>
          </div>
        {/each}
      </dl>
    {:else if proposal === null}
      <p>No ingress proposal is available here.</p>
    {:else}
      <dl class="facts">
        <div><dt>Mode</dt><dd>Manual DNS</dd></div>
        <div><dt>{proposal.guidanceState === 'PREVIOUS' ? 'Previous DNS guidance' : 'DNS guidance'}</dt><dd>{guidance(proposal.record)}</dd></div>
        {#if proposal.revision !== null}<div><dt>Revision</dt><dd>{proposal.revision}</dd></div>{/if}
      </dl>
      {#if proposal.guidanceState === 'PREVIOUS'}
        <Notice tone="warning" title="Previous guidance" line="The Hub configuration changed. Review new guidance before adding a record." />
      {:else if proposal.state === 'SELECTED'}
        <Notice tone="info" title="Manual guidance selected" line={proposal.record === null ? 'DNS proof is pending. Configure an eligible public Hub address before adding a record.' : 'DNS proof is pending. Choose an exact route name before adding a record.'} />
      {:else if proposal.state === 'EXPIRED' || proposal.state === 'REQUESTER_UNAVAILABLE'}
        <Notice tone="warning" title="Prepare a fresh proposal" line={proposal.state === 'EXPIRED' ? 'This proposal expired.' : 'The requester is no longer authorized.'} />
      {:else if inApp}
        {#if review !== null}<MarkdownLink text="Review in browser" href={review} />{/if}
      {:else}
        {#if failure}<p role="alert">{failure}</p>
        {:else if !uncertain}<p>Confirm this exact zone and target for manual DNS guidance.</p>{/if}
        <FormButton reflow tone="primary" {busy} onclick={() => void select()}>
          {uncertain ? 'Read proposal again' : 'Confirm manual ingress'}
        </FormButton>
      {/if}
    {/if}
    <h3>Verification</h3>
    <dl class="facts evidence">
      <div><dt>DNS proof</dt><dd>{found.dnsProof === 'PENDING' ? 'Pending' : 'Unknown'}</dd></div>
      <div><dt>Origin reachability</dt><dd>{found.originReachability === 'PENDING' ? 'Pending' : 'Unknown'}</dd></div>
      <div><dt>Certificate</dt><dd>{found.certificate === 'PENDING' ? 'Pending' : 'Unknown'}</dd></div>
      <div><dt>Serving</dt><dd>{found.serving === 'PENDING' ? 'Pending' : 'Unknown'}</dd></div>
    </dl>
  {/if}
  {#if failure && (!proposal || request === null)}<p role="alert">{failure}</p>{/if}
</section>

<style>
  .ingress { max-inline-size: 52rem; display: grid; grid-template-columns: minmax(0, 1fr); justify-items: start; gap: var(--space-4); }
  h2, h3, p, dl, dd { margin: 0; }
  h2 { font-size: var(--text-lg); }
  h3 { margin-block-start: var(--space-3); font-size: var(--text-md); }
  p, dl { font-size: var(--text-sm); }
  .ingress [role='alert'] { color: var(--status-down-text); overflow-wrap: anywhere; }
  .zone { font-size: var(--text-md); }
  a { color: var(--accent); text-underline-offset: 0.15em; }
  p, dd { color: var(--text-secondary); }
  .zone { color: var(--text); font-family: var(--font-mono); overflow-wrap: anywhere; }
  .facts {
    display: grid;
    inline-size: 100%;
    grid-template-columns: repeat(auto-fit, minmax(min(12rem, 100%), 1fr));
    gap: var(--space-4);
    overflow-wrap: anywhere;
  }
  .facts:not(.modes) {
    box-sizing: border-box;
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    padding: var(--space-4);
  }
  .evidence { grid-template-columns: repeat(auto-fit, minmax(min(9rem, 100%), 1fr)); }
  .facts dt { font-weight: var(--weight-medium); }
  .facts dd { margin-block-start: var(--space-1); }
  .new-proposal { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-3); }
  .modes { padding-block-start: var(--space-3); border-block-start: var(--border-thin) solid var(--border-subtle); }
</style>
