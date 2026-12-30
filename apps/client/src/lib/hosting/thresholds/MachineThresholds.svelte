<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import { thresholdApi, type DeviceThresholdAlert } from './api';
  import { evidenceLabel, formatBasisPoints, formatMinuteMean, formatMoment } from './words';

  const { deviceId, calls }: { deviceId: string; calls: ReturnType<typeof thresholdApi> } = $props();
  const title = $props.id();
  const panel = `${title}-details`;
  let expanded = $state(false);
  let rows = $state.raw<DeviceThresholdAlert[] | null>(null);
  let pending = $state(false);
  let readProblem = $state(false);
  let sequence = 0;
  let heading: HTMLHeadingElement;

  function retry(): void {
    // The retry button disappears during loading. Keep Tab at this panel's actions.
    heading.focus();
    void load(deviceId);
  }

  async function load(id: string, source?: EventTarget | null): Promise<void> {
    const ticket = ++sequence;
    pending = true;
    readProblem = false;
    try {
      const answer = await calls.alerts(id);
      if (ticket !== sequence || id !== deviceId) return;
      // A failed refresh removes its button. Never take focus back if the operator moved on.
      if (!answer.ok && source === document.activeElement) heading.focus();
      rows = answer.ok ? answer.value.deviceThresholdAlerts : null;
      readProblem = !answer.ok;
    } finally {
      if (ticket === sequence && id === deviceId) pending = false;
    }
  }

  $effect(() => {
    const id = deviceId;
    if (!expanded) return;
    rows = null;
    void load(id);
    return () => { sequence += 1; };
  });
</script>

<section class="thresholds" aria-labelledby={title}>
  <header>
    <h3 id={title} tabindex="-1" bind:this={heading}>CPU &amp; memory thresholds</h3>
    <div class="controls">
      {#if expanded && rows !== null}
        <FormButton tone="ghost" icon="carbon:renew" busy={pending} onclick={(event) => void load(deviceId, event.currentTarget)}>Refresh</FormButton>
      {/if}
      <FormButton tone="ghost" aria-controls={expanded ? panel : undefined} aria-expanded={expanded} onclick={() => { expanded = !expanded; }}>
        {expanded ? 'Hide thresholds' : 'Read thresholds'}
      </FormButton>
    </div>
  </header>

  {#if expanded}
    <div class="readout" id={panel} aria-busy={pending}>
      {#if pending && rows === null}
        <LoadingState label="Reading threshold observations" />
      {:else if readProblem}
        <p role="status">Threshold observations are unavailable for this device.</p>
        <FormButton tone="ghost" icon="carbon:renew" onclick={retry}>Read again</FormButton>
      {:else if rows?.length === 0}
        <p role="status">No threshold rules for this device.</p>
      {:else}
        <div class="rules">
          {#each rows ?? [] as rule (rule.id)}
            <article>
              <div class="rule-heading">
                <h4>{rule.metric === 'CPU' ? 'CPU' : 'Memory'} <span>{formatBasisPoints(rule.thresholdBasisPoints)}</span></h4>
                <span class:above={rule.evidence.state === 'ABOVE'} class="evidence">{evidenceLabel(rule.evidence.state)}</span>
              </div>
              <dl>
                <div><dt>Summaries</dt><dd>{rule.evidence.observedSlots} of {rule.evidence.expectedSlots}</dd></div>
                <div><dt>Window ended</dt><dd>{formatMoment(rule.evidence.windowEnd)}</dd></div>
                <div><dt>Observed</dt><dd>{formatMoment(rule.evidence.observedAt)}</dd></div>
                <div>
                  <dt>Minute means</dt>
                  <dd class="means">
                    {#each rule.evidence.minuteMeansPercent as mean, index (index)}
                      <span aria-label={mean === null ? 'Unavailable summary' : undefined}>{formatMinuteMean(mean)}</span>
                    {/each}
                  </dd>
                </div>
                <div><dt>Incident</dt><dd>{rule.incident ? `Open since ${formatMoment(rule.incident.openedWindowEnd)}` : 'None open'}</dd></div>
                <div><dt>Delivery mute</dt><dd>{rule.deliveryMuted ? `Until ${formatMoment(rule.muteUntil)}` : 'Off'}</dd></div>
              </dl>
            </article>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</section>

<style>
  .thresholds {
    margin-block: var(--space-6);
  }

  header,
  .rule-heading,
  .controls,
  .means {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-2);
  }

  h3, h4, p, dl, dd {
    margin: 0;
  }

  h3:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }

  h3 {
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  h4 {
    font-size: var(--text-base);
    font-weight: var(--weight-medium);
  }

  h4 span {
    margin-inline-start: var(--space-2);
    font-family: var(--font-mono);
  }

  .readout {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    margin-block-start: var(--space-3);
  }

  .rules {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 19rem), 1fr));
    gap: var(--space-3);
    justify-self: stretch;
  }

  article {
    container-type: inline-size;
    min-inline-size: 0;
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-4);
  }

  .means {
    justify-content: start;
    font-variant-numeric: tabular-nums;
  }

  .evidence, p, dt {
    color: var(--text-secondary);
  }

  .above {
    color: var(--status-warning-text);
  }

  dl {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3);
    margin-block-start: var(--space-4);
  }

  @container (max-width: 17rem) {
    dl { grid-template-columns: minmax(0, 1fr); }
  }

  dt {
    font-size: var(--text-sm);
  }

  dd {
    overflow-wrap: anywhere;
  }
</style>
