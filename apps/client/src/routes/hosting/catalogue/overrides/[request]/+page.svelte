<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { overrideApi, type Review } from '$lib/catalogue/overrides/api';
  import PlanDetails from '$lib/catalogue/overrides/PlanDetails.svelte';
  import { sameReview, timestamp } from '$lib/catalogue/overrides/values';
  import { enumWords } from '$lib/catalogue/entry';
  import { useHub } from '$lib/hub/context';
  import LoadingState from '$lib/states/LoadingState.svelte';

  const api = overrideApi(useHub());
  let request = $state.raw<Review | null>(null);
  let loading = $state(true);
  let busy = $state(false);
  let code = $state<string | number | null>('');
  let failure = $state('');
  let readbackRequired = $state(false);
  let clock = $state(Date.now());
  let generation = 0;
  const fresh = $derived(request?.admission.state === 'CHECKED' && request.admission.expiresAt !== null
    && new Date(request.admission.expiresAt).valueOf() > clock);

  $effect(() => {
    const id = page.params['request'] ?? '';
    const active = ++generation;
    request = null;
    code = '';
    loading = true;
    busy = false;
    failure = '';
    readbackRequired = false;
    untrack(() => { void read(id, active); });
    const timer = setInterval(() => {
      clock = Date.now();
      if (!fresh) code = '';
      if (!busy && request?.admission.state === 'CHECKING') void read(id, active);
    }, 2000);
    return () => { generation += 1; clearInterval(timer); };
  });

  async function read(id: string, active: number): Promise<void> {
    if (busy) return;
    code = '';
    busy = true;
    try {
      const result = await api.review(id);
      if (active !== generation) return;
      const next = result.ok ? result.value.catalogueOverrideReview : null;
      if (next?.id !== id || (request !== null && !sameReview(request, next))) {
        readbackRequired = true;
        failure = 'The Hub could not confirm the exact review. Try reading it again.';
        return;
      }
      request = next;
      readbackRequired = false;
      failure = '';
    } finally {
      if (active === generation) { loading = false; busy = false; }
    }
  }

  async function check(current: Review): Promise<void> {
    if (busy || readbackRequired || current.state !== 'PENDING_REVIEW' || current.blocker !== 'OPERATOR_APPROVAL_REQUIRED') return;
    const active = generation;
    busy = true;
    failure = '';
    try {
      code = '';
      const answer = await api.check(current.id, current.revision);
      if (active !== generation) return;
      const next = answer.ok ? answer.value.checkCatalogueOverrideAdmission : null;
      if (next !== null && sameReview(current, next)) request = next;
      else {
        readbackRequired = true;
        failure = 'The check could not be confirmed. Refresh status before checking again.';
      }
    } finally {
      if (active === generation) busy = false;
    }
  }

  async function approve(event: SubmitEvent, current: Review): Promise<void> {
    event.preventDefault();
    clock = Date.now();
    if (!fresh) { code = ''; return; }
    if (readbackRequired || busy || typeof code !== 'string' || !/^[0-9]{6}$/.test(code)) return;
    const active = generation;
    const totpCode = code;
    code = '';
    busy = true;
    failure = '';
    try {
      const answer = await api.approve({ id: current.id, revision: current.revision, planDigest: current.plan.digest, totpCode });
      if (active !== generation) return;
      const next = answer.ok ? answer.value.approveCatalogueOverride : null;
      if (next !== null && sameReview(current, next) && next.jobId !== null && next.state === 'QUEUED') request = next;
      else {
        readbackRequired = true;
        failure = 'Approval could not be confirmed. Read the exact request before trying again.';
      }
    } finally {
      if (active === generation) busy = false;
    }
  }
</script>

<a href={resolve('/hosting/catalogue')}>Back to Catalogue</a>
{#if loading}
  <LoadingState label="Reading Catalogue override request" />
{:else if request === null}
  <section class="card">
    <h2>Review unavailable</h2>
    <p>Open this request in the separate browser session signed in to its operator.</p>
    <FormButton tone="secondary" {busy} onclick={() => void read(page.params['request'] ?? '', generation)}>Read request again</FormButton>
  </section>
{:else}
  {@const exact = request}
  <section class="card" aria-labelledby="catalogue-override-heading">
    <header>
      <h2 id="catalogue-override-heading">Review {exact.plan.entryName} configuration</h2>
      <p>{exact.plan.entryVersion} · {enumWords(exact.state)}</p>
    </header>
    {#if exact.jobId !== null}
      <dl class="job" aria-label="Apply receipt">
        <div><dt>Apply state</dt><dd>{exact.jobState === null ? 'Waiting for status' : enumWords(exact.jobState)}</dd></div>
        <div><dt>Observed health</dt><dd>{exact.health === null ? 'Waiting for observation' : enumWords(exact.health)}</dd></div>
        {#if exact.outcome !== null}<div><dt>Outcome</dt><dd>{enumWords(exact.outcome)}</dd></div>{/if}
        <div class="job-id"><dt>Apply job</dt><dd><code>{exact.jobId}</code></dd></div>
      </dl>
    {/if}
    <PlanDetails plan={exact.plan} />
    <dl class="receipt" aria-label="Request receipt">
      <dt>Application ID</dt><dd><code>{exact.applicationId}</code></dd>
      <dt>Request ID</dt><dd><code>{exact.id}</code></dd>
      <dt>Request expires</dt><dd><time datetime={exact.expiresAt}>{timestamp(exact.expiresAt)}</time></dd>
    </dl>
    <section class="admission" aria-labelledby="override-admission-title">
      <h3 id="override-admission-title">Machine admission</h3>
      {#if readbackRequired}
        <p role="alert">{failure}</p>
      {:else}
        <p class="check-state" role="status">{exact.admission.state === 'CHECKED' && !fresh ? 'Check expired' : enumWords(exact.admission.state)}
          {#if exact.admission.reason !== null} · {enumWords(exact.admission.reason)}{/if}
        </p>
        {#if exact.state === 'PENDING_REVIEW' && exact.blocker === 'OPERATOR_APPROVAL_REQUIRED'}
          <p>{exact.admission.state === 'CHECKED' && !fresh ? 'Check the machine again before approval.' : 'The check reserves no resources and starts no install.'}</p>
        {/if}
        {#if exact.admission.readAt !== null}<p>Observed <time datetime={exact.admission.readAt}>{timestamp(exact.admission.readAt, 'medium')}</time></p>{/if}
        {#if exact.admission.expiresAt !== null}<p>Valid until <time datetime={exact.admission.expiresAt}>{timestamp(exact.admission.expiresAt, 'medium')}</time></p>{/if}
      {/if}
      {#if exact.state === 'PENDING_REVIEW' && exact.blocker === 'OPERATOR_APPROVAL_REQUIRED' && exact.admission.state !== 'CHECKING'}
        <FormButton reflow tone="secondary" {busy} disabled={readbackRequired} onclick={() => void check(exact)}>Check machine</FormButton>
      {/if}
    </section>
    {#if exact.state === 'PENDING_REVIEW' && exact.blocker === 'OPERATOR_APPROVAL_REQUIRED' && fresh && !readbackRequired}
      <form onsubmit={(event) => void approve(event, exact)}>
        <label for="override-totp">Authenticator code</label>
        <Input id="override-totp" disabled={busy} type="text" autocomplete="one-time-code" inputmode="numeric" pattern={'[0-9]{6}'} maxlength={6} bind:value={code} required mono />
        <FormButton reflow tone="primary" type="submit" {busy}>Approve and queue apply</FormButton>
      </form>
    {:else if exact.blocker === 'HOSTED_APPROVAL_UNAVAILABLE'}
      <p>Hosted Hubs can track this request. Machine admission and approval require a self-hosted Hub.</p>
    {/if}
    <FormButton reflow tone={readbackRequired ? 'secondary' : 'ghost'} {busy} onclick={() => void read(exact.id, generation)}>Refresh status</FormButton>
  </section>
{/if}

<style>
  .card {
    container-type: inline-size;
    min-inline-size: 0;
    overflow-wrap: anywhere;
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--space-4);
    margin-block-start: var(--space-3);
    padding: var(--space-5);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  h2, h3, p, dl, dd { margin: 0; }
  a { color: var(--accent); }
  p, dt { color: var(--text-secondary); }
  code { overflow-wrap: anywhere; }
  form, .admission { display: grid; justify-items: start; gap: var(--space-2); }
  .card :global(button) { justify-self: start; }

  .job {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 12rem), 1fr));
    gap: var(--space-3);
    padding: var(--space-3);
    background: var(--surface-base);
    border-radius: var(--radius-md);
  }

  .job dt, .job code, .receipt { font-size: var(--text-sm); }
  .job-id { grid-column: 1 / -1; }
  .check-state { font-weight: var(--weight-medium); color: var(--text); }

  .receipt {
    display: grid;
    grid-template-columns: minmax(7rem, 1fr) minmax(0, 3fr);
    gap: var(--space-2) var(--space-4);
  }

  .admission {
    padding-block: var(--space-3);
    border-block: var(--border-thin) solid var(--border-subtle);
  }

  h2 { font-size: var(--text-lg); font-weight: var(--weight-medium); }
  h3 { font-size: var(--text-md); font-weight: var(--weight-medium); }
  header { display: grid; gap: var(--space-1); }
  header p { font-size: var(--text-sm); }

  @container (max-width: 32rem) {
    .receipt { grid-template-columns: minmax(0, 1fr); gap: var(--space-1); }
    dt { font-size: var(--text-sm); }
  }
</style>
