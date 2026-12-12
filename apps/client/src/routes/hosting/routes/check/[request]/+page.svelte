<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { tick } from 'svelte';
  import { proofReviewApi, type Review, type SavedProof } from '$lib/application-routes/proof-review/api';
  import { nextStep, proofWords, routeKinds, sameTarget, statusOf } from '$lib/application-routes/proof-review/words';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { useHub } from '$lib/hub/context';
  import LoadingState from '$lib/states/LoadingState.svelte';

  const calls = proofReviewApi(useHub());
  const id = $props.id();
  const titleId = `${id}-title`;
  const codeId = `${id}-code`;
  const date = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });
  let loadState = $state<'loading' | 'unavailable' | 'ready'>('loading');
  let request = $state.raw<Review | null>(null);
  let saved = $state.raw<SavedProof | null>(null);
  let code = $state<string | number | null>('');
  let problem = $state('');
  let submitting = $state(false);
  let readRevision = $state(0);
  let resultHeading = $state<HTMLElement | null>(null);

  function current(target: string, revision: number): boolean {
    return page.params['request'] === target && readRevision === revision;
  }

  function matches(value: Review | null, target: string): value is Review {
    return value?.id === target && (value.receipt === null || value.receipt.routeId === value.routeId);
  }

  async function read(target: string, revision: number): Promise<void> {
    const first = await calls.review(target);
    if (!current(target, revision)) return;
    const proposal = first.ok ? first.value.hostingRouteCheckReview : null;
    if (!matches(proposal, target)) {
      loadState = 'unavailable';
      return;
    }
    request = proposal;
    if (proposal.state === 'PENDING_REVIEW' && proposal.blocker === 'OPERATOR_APPROVAL_REQUIRED') {
      const observed = await calls.saved(proposal.routeId);
      const after = await calls.review(target);
      if (!current(target, revision)) return;
      const verified = after.ok ? after.value.hostingRouteCheckReview : null;
      if (!matches(verified, target)) {
        request = null;
        loadState = 'unavailable';
        return;
      }
      request = verified;
      const route = observed.ok ? observed.value.applicationRoute : null;
      if (verified.revision === proposal.revision && verified.state === 'PENDING_REVIEW'
        && verified.blocker === 'OPERATOR_APPROVAL_REQUIRED' && route !== null && sameTarget(verified, route)) {
        saved = route;
      }
    }
    loadState = 'ready';
  }

  $effect(() => {
    const target = page.params['request'] ?? '';
    const revision = readRevision;
    loadState = 'loading';
    request = null;
    saved = null;
    problem = '';
    code = '';
    submitting = false;
    void read(target, revision);
  });

  function reload(): void {
    readRevision += 1;
  }

  async function approve(event: SubmitEvent, proposal: Review): Promise<void> {
    event.preventDefault();
    if (submitting || problem !== '' || saved === null || typeof code !== 'string' || !/^[0-9]{6}$/u.test(code)) return;
    const revision = readRevision;
    submitting = true;
    const result = calls.approve({ id: proposal.id, revision: proposal.revision, totpCode: code });
    code = '';
    try {
      const answer = await result;
      if (!current(proposal.id, revision)) return;
      const next = answer.ok ? answer.value.approveHostingRouteCheck : null;
      if (matches(next, proposal.id) && next.revision === proposal.revision && next.routeId === proposal.routeId) {
        request = next;
        saved = null;
        await tick();
        resultHeading?.focus();
      } else {
        problem = !answer.ok && answer.error.code === 'FORBIDDEN'
          ? 'Approval was refused. Read the request again before using another code.'
          : 'The Hub did not confirm the result. Read this request again to see its saved state.';
      }
    } finally {
      if (current(proposal.id, revision)) submitting = false;
    }
  }
</script>

{#if loadState === 'loading'}
  <LoadingState label="Reading route check review" />
{:else if loadState === 'unavailable' || request === null}
  <section class="review" aria-labelledby={titleId}>
    <h2 id={titleId}>Route check unavailable</h2>
    <p>Sign in as the operator who owns this request.</p>
    <FormButton tone="ghost" onclick={reload}>Read again</FormButton>
  </section>
{:else}
  {@const proposal = request}
  <section class="review" aria-labelledby={titleId}>
    <header class="heading">
      <div>
        <h2 id={titleId}>Review route DNS check</h2>
        <p class="name">{proposal.name}</p>
      </div>
      <p role="status">{statusOf(proposal)}</p>
    </header>

    {#if proposal.receipt !== null}
      {@const receipt = proposal.receipt}
      <section class="receipt" aria-label="DNS check receipt">
        <h3 tabindex="-1" bind:this={resultHeading}>{receipt.observation === 'VERIFIED' ? 'Ownership verified' : 'Ownership not verified'}</h3>
        <p>{nextStep(receipt.waitsFor)}.</p>
        <dl class="facts compact">
          <div><dt>Checked</dt><dd><time datetime={receipt.checkedAt}>{date.format(new Date(receipt.checkedAt))}</time></dd></div>
          <div><dt>Proof</dt><dd>{proofWords[receipt.proof]}</dd></div>
          <div><dt>Consecutive unsuccessful checks</dt><dd>{receipt.failedReads}</dd></div>
        </dl>
        <p><a href={resolve(`/hosting/routes?route=${encodeURIComponent(proposal.routeId)}`)}>Open route for current serving state</a></p>
      </section>
    {/if}

    <dl class="facts">
      <div><dt>Route type</dt><dd>{routeKinds[proposal.kind]}</dd></div>
      <div><dt>Access</dt><dd>{proposal.access === 'PUBLIC' ? 'Public' : 'Private'}</dd></div>
      <div><dt>Proof rule</dt><dd>{proposal.rule === 'HUB_BOUND_TXT' ? 'Hub-bound TXT value' : 'Configured public address'}</dd></div>
      {#if proposal.port !== null}<div><dt>Application port</dt><dd>{proposal.port}</dd></div>{/if}
      {#if proposal.listenPort !== null}<div><dt>Listen port</dt><dd>{proposal.listenPort}</dd></div>{/if}
      {#if proposal.protocol !== null}<div><dt>Protocol</dt><dd>{proposal.protocol}</dd></div>{/if}
      <div class="wide"><dt>Application</dt><dd><code>{proposal.applicationId}</code></dd></div>
      <div class="wide"><dt>Machine</dt><dd><a href={resolve('/hosting/machines/[machine]', { machine: proposal.deviceId })}><code>{proposal.deviceId}</code></a></dd></div>
      <div class="wide"><dt>Exact route</dt><dd><code>{proposal.routeId}</code></dd></div>
    </dl>

    {#if proposal.state === 'PENDING_REVIEW' && proposal.blocker === 'OPERATOR_APPROVAL_REQUIRED' && saved !== null}
      <form onsubmit={(event) => void approve(event, proposal)}>
        <p>Starting proof · <strong>{proofWords[saved.proof]}</strong>{#if saved.checkedAt !== null} · <time datetime={saved.checkedAt}>{date.format(new Date(saved.checkedAt))}</time>{/if}</p>
        <p>Approval runs one bounded DNS check. If ownership proof is lost, the Hub may stop serving this route.</p>
        <div class="actions">
          <div class="code">
            <label for={codeId}>Authenticator code</label>
            <Input id={codeId} type="text" autocomplete="one-time-code" inputmode="numeric" pattern={'[0-9]{6}'} maxlength={6} bind:value={code} disabled={submitting || problem !== ''} required mono />
          </div>
          <FormButton type="submit" tone="primary" busy={submitting} disabled={problem !== ''}>Approve DNS check</FormButton>
        </div>
      </form>
    {:else if proposal.state === 'PENDING_REVIEW' && proposal.blocker === 'OPERATOR_APPROVAL_REQUIRED'}
      <p>Read the current proof before approving this route.</p>
    {:else if proposal.state === 'CHECKING'}
      <p>Read this request again to see the result of the same attempt.</p>
    {:else if proposal.state === 'EXPIRED' || proposal.state === 'NOT_APPLIED' || proposal.state === 'INDETERMINATE' || proposal.blocker === 'REVIEW_STALE'}
      <p>Prepare a new request for another check of this route.</p>
    {/if}
    {#if problem !== ''}<p role="alert">{problem}</p>{/if}
    <footer>
      <div>Request <code>{proposal.id}</code> · Revision {proposal.revision}</div>
      {#if proposal.state === 'PENDING_REVIEW'}<div>Approve by <time datetime={proposal.expiresAt}>{date.format(new Date(proposal.expiresAt))}</time></div>{/if}
      <FormButton size="sm" tone="ghost" onclick={reload} disabled={submitting}>Read again</FormButton>
    </footer>
  </section>
{/if}

<style>
  .review, form, .receipt, .code { display: grid; gap: var(--space-3); }
  .review {
    max-inline-size: 64rem;
    min-inline-size: 0;
    padding: clamp(var(--space-3), 3vw, var(--space-6));
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }
  .heading, .actions, footer {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-4);
    justify-content: space-between;
    align-items: baseline;
  }
  h2, h3, dl, dd, p { margin: 0; }
  h2 { font-size: var(--text-xl); }
  h3 { font-size: var(--text-lg); }
  .name, code { overflow-wrap: anywhere; }
  .name { margin-block-start: var(--space-1); font-size: var(--text-base); }
  .heading p[role='status'], dt, footer { color: var(--text-secondary); }
  .receipt {
    padding: var(--space-4);
    border-inline-start: calc(var(--border-thin) * 2) solid var(--accent);
    background: var(--surface-base);
  }
  .facts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 10rem), 1fr));
    gap: var(--space-3) var(--space-4);
    padding-block: var(--space-4);
    border-block: var(--border-thin) solid var(--border-subtle);
  }
  .facts .wide { grid-column: 1 / -1; }
  .compact { padding-block: var(--space-2); border-block: 0; }
  .actions { justify-content: start; align-items: end; }
  .code { inline-size: min(100%, 10rem); }
  footer { font-size: var(--text-sm); }
  a { color: var(--accent); }
</style>
