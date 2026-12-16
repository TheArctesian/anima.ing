<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { tick } from 'svelte';
  import { acceptedRemoval, routeRemovalApi, type RemovalReceipt, type RemovalReview, type RemovalTarget } from '$lib/application-routes/removal/api';
  import { kindAndAccess, shownTime } from '$lib/application-routes/route';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { useHub } from '$lib/hub/context';
  import KeyValueList from '$lib/page/KeyValueList.svelte';
  import type { Pair } from '$lib/page/pair';
  import LoadingState from '$lib/states/LoadingState.svelte';

  const calls = routeRemovalApi(useHub());
  const id = $props.id();
  const titleId = `${id}-title`;
  const codeId = `${id}-code`;
  const reviewedRecords = {
    CERTIFICATE_AND_KEY: 'Local certificate and its sealed private key',
    TRAFFIC_COUNTERS: 'Local traffic counters',
  } as const;
  const waits = {
    PROOF: 'Waiting for ownership proof',
    MACHINE_CONSENT: 'Waiting for machine consent',
    APPLICATION_RECORD: 'Waiting for the application record',
    CERTIFICATE: 'Waiting for a certificate',
  } as const;
  type Verification = 'unread' | 'checking' | 'absent' | 'unconfirmed';

  let view = $state.raw<RemovalReview | null>(null);
  let loading = $state(true);
  let readRevision = $state(0);
  let code = $state<string | number | null>('');
  let busy = $state(false);
  let problem = $state('');
  let needsReview = $state(false);
  let verification = $state<Verification>('unread');
  let receiptTitle = $state<HTMLElement>();

  function current(id: string, revision: number): boolean {
    return page.params['request'] === id && readRevision === revision;
  }

  async function verify(receipt: RemovalReceipt, id: string, revision: number): Promise<void> {
    if (receipt.routeId === '' || verification === 'checking') return;
    verification = 'checking';
    const answer = await calls.verify(receipt.routeId);
    if (!current(id, revision) || view?.request.receipt?.routeId !== receipt.routeId) return;
    verification = answer.ok && answer.value.applicationRoute === null ? 'absent' : 'unconfirmed';
  }

  async function read(id: string, revision: number): Promise<void> {
    const answer = await calls.read(id);
    if (!current(id, revision)) return;
    const review = answer.ok ? answer.value.hostingRouteRemovalReview : null;
    view = review?.request.id === id ? review : null;
    loading = false;
    const receipt = view?.request.receipt;
    if (view?.request.state === 'REMOVED' && receipt !== null && receipt !== undefined) {
      await verify(receipt, id, revision);
    }
  }

  $effect(() => {
    const id = page.params['request'] ?? '';
    const revision = readRevision;
    view = null;
    loading = true;
    problem = '';
    needsReview = false;
    code = '';
    verification = 'unread';
    void read(id, revision);
  });

  function facts(target: RemovalTarget): Pair[] {
    const pairs: Pair[] = [
      { label: 'Route ID', value: target.routeId, mono: true },
      { label: 'Kind and access', value: kindAndAccess(target) },
      { label: 'Stored application ID', value: target.applicationId, mono: true },
      { label: 'Stored machine ID', value: target.deviceId, mono: true },
      { label: 'Serving state', value: target.waitsFor === null ? 'Serving' : waits[target.waitsFor] },
    ];
    if (target.redirectHost !== null) pairs.push({ label: 'Redirect hostname', value: target.redirectHost, mono: true });
    if (target.port !== null) pairs.push({ label: 'Application port', value: String(target.port), mono: true });
    if (target.listenPort !== null) pairs.push({ label: 'Hub listen port', value: String(target.listenPort), mono: true });
    if (target.protocol !== null) pairs.push({ label: 'Protocol', value: target.protocol, mono: true });
    return pairs;
  }

  function canApprove(review: RemovalReview): boolean {
    return review.request.state === 'PENDING_REVIEW'
      && review.request.blocker === 'OPERATOR_APPROVAL_REQUIRED'
      && review.target !== null
      && review.reviewDigest !== null
      && !needsReview;
  }

  async function approve(event: SubmitEvent, review: RemovalReview): Promise<void> {
    event.preventDefault();
    if (busy || !canApprove(review) || typeof code !== 'string' || !/^[0-9]{6}$/u.test(code)) return;
    const { request, target, reviewDigest } = review;
    if (target === null || reviewDigest === null) return;
    busy = true;
    problem = '';
    const revision = readRevision;
    const answer = calls.approve({ id: request.id, revision: request.revision, reviewDigest, totpCode: code });
    code = '';
    try {
      const result = await answer;
      if (!current(request.id, revision)) return;
      const next = result.ok ? result.value.approveHostingRouteRemoval : null;
      if (acceptedRemoval(next, request, target.routeId)) {
        view = { request: next, target: null, reviewDigest: null, issue: null };
        await tick();
        receiptTitle?.focus();
        await verify(next.receipt, request.id, revision);
      } else if (!result.ok && result.error.code === 'FORBIDDEN') {
        problem = 'Approval was refused. Check your browser sign-in and use a fresh authenticator code.';
      } else {
        needsReview = true;
        problem = 'Read the request again to check what the Hub recorded.';
      }
    } finally {
      busy = false;
    }
  }
</script>

<section class="review" aria-labelledby={titleId}>
  <header>
    <h2 id={titleId}>Review route removal</h2>
    <a href={resolve('/hosting/routes')}>Back to Routes</a>
  </header>

  {#if loading}
    <LoadingState label="Reading route removal request" />
  {:else if view === null}
    <p role="status">Sign in to this Hub’s browser as the operator who owns the request.</p>
    <div><FormButton onclick={() => { readRevision += 1; }}>Read request again</FormButton></div>
  {:else if view.request.state === 'REMOVED' && view.request.receipt !== null}
    {@const receipt = view.request.receipt}
    {@const expected = view.request.id}
    <div class="receipt">
      <h3 tabindex="-1" bind:this={receiptTitle}>Removal receipt</h3>
      <p role="status">
        {#if verification === 'absent'}Removed. The original route ID is absent from the Hub.
        {:else if verification === 'checking'}The Hub recorded removal. Checking the original route ID.
        {:else}The Hub recorded removal. The fresh lookup could not confirm the original route is absent.
        {/if}
      </p>
      <KeyValueList pairs={[
        { label: 'Removed route ID', value: receipt.routeId, mono: true },
        { label: 'Removal recorded', value: shownTime(receipt.removedAt) },
      ]} />
      {#if verification === 'unconfirmed'}
        <div><FormButton onclick={() => void verify(receipt, expected, readRevision)}>Read original route again</FormButton></div>
      {/if}
    </div>
  {:else}
    {@const review = view}
    {@const target = review.target}
    {#if target !== null}
      <h3 class="route-name">{target.name}</h3>
      <KeyValueList pairs={facts(target)} />
    {/if}
    {#if canApprove(review) && target !== null}
      <form onsubmit={(event) => void approve(event, review)}>
        <section class="effects" aria-label="What will be removed">
          <h3>What will be removed</h3>
          <ul>
            <li>The stored route for {target.name}</li>
            {#each target.localRecords as record (record)}<li>{reviewedRecords[record]}</li>{/each}
          </ul>
          <p>Existing connections may continue until their sessions end.</p>
        </section>
        <div class="actions">
          <div class="code">
            <label for={codeId}>Authenticator code</label>
            <Input id={codeId} type="text" autocomplete="one-time-code" inputmode="numeric" pattern={'[0-9]{6}'} maxlength={6} bind:value={code} required mono />
          </div>
          <FormButton tone="danger" type="submit" {busy}
            onfocus={(event) => {
              const button = event.currentTarget;
              if (button.matches(':focus-visible')) button.scrollIntoView({ block: 'center' });
            }}>Approve route removal</FormButton>
        </div>
      </form>
    {:else if review.request.state === 'EXPIRED'}
      <p role="status">This request expired. Prepare a fresh request with the current route ID.</p>
    {:else if review.issue === 'TARGET_CHANGED_OR_MISSING'}
      <p role="status">The original route changed or is missing. Check its ID in Routes before preparing another request.</p>
    {:else if review.request.blocker === 'HOSTED_APPROVAL_UNAVAILABLE'}
      <p role="status">This hosted Hub supports scoped request tracking. Browser approval is available on self-hosted Hubs.</p>
    {/if}
    {#if problem !== ''}
      <p role="alert">{problem}</p>
    {/if}
    {#if needsReview}
      <div><FormButton onclick={() => { readRevision += 1; }}>Read request again</FormButton></div>
    {/if}
    <footer>
      <span>Request <code>{review.request.id}</code></span>
      <span>Revision {review.request.revision} · Expires <time datetime={review.request.expiresAt}>{shownTime(review.request.expiresAt)}</time></span>
    </footer>
  {/if}
</section>

<style>
  .review, form, .receipt {
    display: grid;
    gap: var(--space-4);
    min-inline-size: 0;
  }

  .review {
    padding: var(--space-5);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  header, .actions, footer {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-4);
  }

  header a { color: var(--accent); }
  h2, h3, p, ul { margin: 0; }
  h2 { font-size: var(--text-xl); }
  h3 { font-size: var(--text-base); }
  code, .route-name { overflow-wrap: anywhere; }

  .effects {
    display: grid;
    gap: var(--space-2);
  }

  ul { padding-inline-start: var(--space-5); }

  .effects p, footer {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .actions { align-items: end; justify-content: start; }

  .code {
    display: grid;
    gap: var(--space-1);
    inline-size: min(100%, 10rem);
  }

  footer {
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }
</style>
