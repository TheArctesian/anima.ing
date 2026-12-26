<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import '$lib/application-routes/review.css';
  import { tick } from 'svelte';
  import { routeReviewApi, type Review } from '$lib/application-routes/requests/api';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { useHub } from '$lib/hub/context';
  import LoadingState from '$lib/states/LoadingState.svelte';

  const calls = routeReviewApi(useHub());
  const id = $props.id();
  const titleId = `${id}-title`;
  const codeId = `${id}-code`;
  const date = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

  let view = $state<{ status: 'loading' } | { status: 'unavailable' } | { status: 'ready'; request: Review }>({ status: 'loading' });
  let code = $state<string | number | null>('');
  let busy = $state(false);
  let problem = $state('');
  let readRevision = $state(0);
  let receiptTitle = $state<HTMLElement | null>(null);

  async function read(id: string, revision: number): Promise<void> {
    const result = await calls.read(id);
    if (page.params['request'] !== id || readRevision !== revision) return;
    const request = result.ok ? result.value.hostingRouteReview : null;
    view = request?.id === id ? { status: 'ready', request } : { status: 'unavailable' };
  }

  $effect(() => {
    const id = page.params['request'] ?? '';
    const revision = readRevision;
    view = { status: 'loading' };
    code = '';
    problem = '';
    void read(id, revision);
  });

  function stateOf(request: Review): string {
    if (request.state === 'EXPIRED') return 'Request expired';
    if (request.state === 'REGISTERED') return 'Route registered';
    return request.blocker === 'HOSTED_APPROVAL_UNAVAILABLE' ? 'Hosted approval unavailable' : 'Awaiting your approval';
  }

  function nextStep(wait: Review['waitsFor']): string {
    switch (wait) {
      case 'PROOF': return 'Waiting for ownership proof';
      case 'MACHINE_CONSENT': return 'Waiting for machine consent';
      case 'APPLICATION_RECORD': return 'Waiting for the trusted application record';
      case 'CERTIFICATE': return 'Waiting for a certificate';
      default: return 'Open the route for its current serving state';
    }
  }

  async function approve(event: SubmitEvent, request: Review): Promise<void> {
    event.preventDefault();
    if (busy || typeof code !== 'string' || !/^[0-9]{6}$/.test(code)) return;
    busy = true;
    problem = '';
    const result = calls.approve({ id: request.id, revision: request.revision, totpCode: code });
    code = '';
    try {
      const answer = await result;
      if (view.status !== 'ready' || view.request.id !== request.id) return;
      const receipt = answer.ok ? answer.value.approveHostingRouteRequest : null;
      if (receipt?.id === request.id && receipt.revision === request.revision) {
        view = { status: 'ready', request: receipt };
        await tick();
        receiptTitle?.focus();
      } else {
        problem = !answer.ok && answer.error.code === 'FORBIDDEN'
          ? 'The Hub refused approval. Check your sign-in and enter a fresh authenticator code.'
          : 'The Hub did not return an approval receipt. Read the request again to check its state.';
      }
    } finally {
      busy = false;
    }
  }
</script>

{#if view.status === 'loading'}
  <LoadingState label="Reading private route request" />
{:else if view.status === 'unavailable'}
  <section class="route-review" aria-labelledby={titleId}>
    <h2 id={titleId}>Private route request unavailable</h2>
    <p>Sign in to the Hub as the operator who owns the request.</p>
    <FormButton reflow onclick={() => { readRevision += 1; }}>Read again</FormButton>
  </section>
{:else}
  {@const request = view.request}
  <section class="route-review" aria-labelledby={titleId}>
    <header class="heading">
      <div>
        <h2 id={titleId}>Review private route</h2>
        <p class="name">{request.name}</p>
      </div>
      <p class="status" role="status">{stateOf(request)}</p>
    </header>
    {#if request.routeId !== null}
      <section class="receipt" aria-label="Route receipt">
        <h3 tabindex="-1" bind:this={receiptTitle}>{nextStep(request.waitsFor)}</h3>
        <p><a href={resolve(`/hosting/routes?route=${encodeURIComponent(request.routeId)}`)}>Open registered route</a></p>
        <code>{request.routeId}</code>
      </section>
    {/if}
    <dl class="facts">
      <div class="wide"><dt>Application</dt><dd><code>{request.applicationId}</code></dd></div>
      <div class="wide"><dt>Machine</dt><dd><a href={resolve('/hosting/machines/[machine]', { machine: request.deviceId })}>{request.deviceName}</a> <code>{request.deviceId}</code></dd></div>
      <div><dt>Published TCP port</dt><dd>{request.publishedPort}</dd></div>
      <div><dt>Access</dt><dd>Private HTTPS</dd></div>
    </dl>
    {#if request.sameSiteAsHub}
      <p class="warning">This name shares the Hub’s site. Pages on the route can send requests with the browser’s Hub cookies.</p>
    {/if}

    {#if request.state === 'PENDING_REVIEW' && request.blocker === 'OPERATOR_APPROVAL_REQUIRED'}
      <form onsubmit={(event) => void approve(event, request)}>
        <p>Registration creates a pending route. Ownership proof and the trusted application record are checked separately.</p>
        <div class="actions">
          <div class="code">
            <label for={codeId}>Authenticator code</label>
            <Input id={codeId} type="text" autocomplete="one-time-code" inputmode="numeric" pattern={'[0-9]{6}'} maxlength={6} bind:value={code} required mono />
          </div>
          <FormButton reflow tone="primary" type="submit" {busy}>Approve pending route</FormButton>
        </div>
      </form>
    {:else if request.state === 'EXPIRED'}
      <p>Prepare the route again using the current application and published port.</p>
    {:else if request.state === 'PENDING_REVIEW'}
      <p>This Hub can prepare and track requests. Browser approval is unavailable for hosted Hubs.</p>
    {/if}

    {#if problem !== ''}
      <p role="alert">{problem} <FormButton reflow size="sm" onclick={() => { readRevision += 1; }}>Read again</FormButton></p>
    {/if}
    <footer>
      <span>Request <code>{request.id}</code></span>
      <span>Revision {request.revision} · Expires <time datetime={request.expiresAt}>{date.format(new Date(request.expiresAt))}</time></span>
    </footer>
  </section>
{/if}

<style>
  .route-review [role='alert'] {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-warning);
    font-size: var(--text-sm);
  }

  @media (max-width: 767.98px) {
    .route-review {
      grid-template-columns: minmax(0, 1fr);
      padding: var(--space-2);
    }

    .route-review a {
      display: grid;
      align-content: center;
      min-block-size: var(--target-min-touch);
    }
  }

  @container (max-width: 20rem) {
    .route-review h2 { font-size: var(--text-lg); }
  }
</style>
