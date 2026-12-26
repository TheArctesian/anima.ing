<script lang="ts">
  import DomainStages from '$lib/hosting/domains/DomainStages.svelte';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { ingressApi } from '$lib/hosting/domain-ingress/api';
  import { wildcardApi, type WildcardPreview } from '$lib/hosting/domain-preview/api';
  import { useHub } from '$lib/hub/context';

  const hub = useHub();
  const ingress = ingressApi(hub);
  const wildcard = wildcardApi(hub);
  const request = $derived(page.params.request ?? '');
  let preview = $state<WildcardPreview | null>(null);
  let problem = $state('');
  let busy = $state(true);

  const EVIDENCE = [
    ['ownership', 'DNS ownership'],
    ['wildcard', 'Existing wildcard'],
    ['apex', 'Apex record'],
    ['explicitRecords', 'Explicit names'],
    ['delegation', 'Delegation'],
    ['originReachability', 'Origin reachability'],
    ['certificateCoverage', 'Certificate coverage'],
    ['serving', 'Serving'],
  ] as const;

  async function load(connection: string, signal: AbortSignal): Promise<void> {
    const selected = await ingress.inspect(connection, null);
    if (signal.aborted) return;
    if (!selected.ok) {
      problem = selected.error.message;
    } else {
      const scope = selected.value.hostingDomainIngress;
      const current = scope?.current;
      if (!scope || scope.connectionId !== connection || current?.guidanceState !== 'SELECTED' || current.revision === null) {
        problem = 'Review manual ingress for this connection before previewing a wildcard.';
      } else {
        const answer = await wildcard(connection, current.revision);
        if (signal.aborted) return;
        if (!answer.ok) problem = answer.error.message;
        else {
          const received = answer.value.hostingDomainWildcardPreview;
          if (received && (received.connectionId !== connection || received.zone !== scope.zone || received.ingressRevision !== current.revision)) {
            problem = 'This preview does not match the current ingress. Go back to ingress and review the selection again.';
          } else preview = received;
        }
      }
    }
    busy = false;
  }

  $effect(() => {
    const abort = new AbortController();
    preview = null;
    problem = '';
    busy = true;
    void load(request, abort.signal);
    return () => abort.abort();
  });
</script>

<section class="wildcard" aria-label="Wildcard DNS preview">
  <a href={resolve('/hosting/routes/domain/[request]/ingress', { request })}>Back to ingress</a>
  <DomainStages current="Wildcard preview" />
  <header>
    <h2>Wildcard DNS preview</h2>
    {#if preview !== null}<p class="zone">{preview.zone}</p>{/if}
  </header>
  {#if busy}
    <p role="status">Reading the wildcard preview…</p>
  {:else if problem !== ''}
    <p role="alert">{problem}</p>
  {:else if preview === null}
    <p>No selected domain connection is available here.</p>
  {:else}
    <section class="desired" aria-label="Desired record">
      <div>
        <h3>Desired record</h3>
        <p>Preview only</p>
      </div>
      {#if preview.desired === null}
        <p>Target unconfigured. Configure an eligible public Hub address to see a record.</p>
      {:else}
        <dl class="record">
          <div><dt>Owner</dt><dd><code>{preview.desired.owner}</code></dd></div>
          <div><dt>Type</dt><dd>{preview.desired.kind}</dd></div>
          <div><dt>Value</dt><dd><code>{preview.desired.value}</code></dd></div>
          <div><dt>TTL</dt><dd>{preview.desired.ttlSeconds ?? 'Unspecified'}</dd></div>
        </dl>
      {/if}
    </section>
    <section class="observations" aria-label="Observations">
      <h3>Observations</h3>
      <dl>
        {#each EVIDENCE as [field, label] (field)}
          <div><dt>{label}</dt><dd>{preview.evidence[field] === 'PENDING' ? 'Pending' : 'Unknown'}</dd></div>
        {/each}
      </dl>
    </section>
    <details>
      <summary>Preview reference</summary>
      <dl>
        <div><dt>Ingress revision</dt><dd>{preview.ingressRevision}</dd></div>
        <div><dt>Digest</dt><dd><code>{preview.digest}</code></dd></div>
      </dl>
    </details>
  {/if}
</section>

<style>
  .wildcard { display: grid; gap: var(--space-5); max-inline-size: 52rem; }
  .wildcard > a { justify-self: start; color: var(--accent); text-underline-offset: 0.15em; }
  h2, h3, p, dl, dd { margin: 0; }
  h2 { font-size: var(--text-lg); }
  h3 { font-size: var(--text-md); }
  p, dl { font-size: var(--text-sm); }
  .desired p { color: var(--accent); }
  .observations dl > div { border-block-start: var(--border-thin) solid var(--border-subtle); padding-block-start: var(--space-3); }
  .zone { margin-block-start: var(--space-2); }
  code, .zone { font-family: var(--font-mono); overflow-wrap: anywhere; }
  .desired { display: grid; gap: var(--space-4); padding: var(--space-4); background: var(--surface-raised); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-lg); }
  .desired > div { display: flex; flex-wrap: wrap; justify-content: space-between; gap: var(--space-2); }
  p, dd { color: var(--text-secondary); }
  .observations { display: grid; gap: var(--space-3); }
  .observations dl { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(8rem, 100%), 1fr)); gap: var(--space-4); }
  dl.record, details dl { display: flex; flex-wrap: wrap; gap: var(--space-3) var(--space-5); }
  dl > div { min-inline-size: 0; }
  dt { font-weight: var(--weight-medium); }
  dd { margin-block-start: var(--space-1); }
  details { border-block-start: var(--border-thin) solid var(--border-subtle); padding-block-start: var(--space-3); }
  details dl { margin-block-start: var(--space-3); }
  summary { cursor: pointer; }
  .wildcard [role='alert'] { color: var(--status-down-text); overflow-wrap: anywhere; }

  @media (pointer: coarse), (max-width: 767.98px) {
    .wildcard > a { display: inline-flex; align-items: center; min-block-size: var(--target-min-touch); }
    summary { min-block-size: var(--target-min-touch); }
  }
</style>
