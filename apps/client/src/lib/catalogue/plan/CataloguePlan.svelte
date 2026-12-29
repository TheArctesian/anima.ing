<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import SetupStep from '$lib/hosting/readiness/SetupStep.svelte';
  import type { RecipeReview } from './review.svelte';
  import { formSummary } from './api';
  import { portName } from './requirements';
  import { readStep } from '$lib/hosting/readiness/steps';
  import { composeGuide } from './setup';
  import type { CatalogueCalls } from '../api';
  import type { CatalogueMachine } from '../runs';

  const { review, machines, fixed = null, load }: {
    review: RecipeReview;
    load: CatalogueCalls['plan'];
    machines: readonly CatalogueMachine[];
    fixed?: { readonly id: string; readonly name: string } | null;
  } = $props();
  const target = $derived(fixed?.id ?? (machines.some((machine) => machine.id === review.choice) ? review.choice : ''));
  const current = $derived(review.read?.id === target ? review.read : null);
  const result = $derived(current?.result ?? null);
  const composeStatus = $derived(result?.ok === true ? result.value.composeAdvertisement : null);
  const composeLabel = $derived(composeStatus?.state === 'observed'
    ? composeStatus.value ? 'Recently advertised' : 'No recent advertisement in the Hub'
    : composeStatus === null ? '' : explain(composeStatus.code));
  const READ_PROBLEMS: Readonly<Record<string, string>> = {
    SSH_DISABLED: 'SSH is turned off.',
    SSH_CREDENTIAL_MISSING: 'The Hub has no SSH credential for this machine.',
    SSH_HOST_KEY_NOT_ACCEPTED: 'The Hub has no accepted SSH host key for this machine.',
    RECIPE_SHAPE: 'The recipe requirements could not be read.',
    FORBIDDEN: 'The Hub refused this read.',
    UNAUTHENTICATED: 'The Hub requires sign-in.',
    NOT_FOUND: 'The Hub could not find the record.',
    UNAVAILABLE: 'The Hub could not read this source.',
    CONFLICT: 'The Hub could not read this machine in its current state.',
  };

  function timestamp(time: string): string {
    return new Date(time).toLocaleString();
  }

  function explain(code: string): string {
    return READ_PROBLEMS[code] ?? 'The observation is unavailable.';
  }
</script>

<section class="preview" aria-label="Target plan">
  <div class="heading">
    <div>
      <h4>Target plan</h4>
      <p>Check the recipe and the machine’s reported ports before a separate install.</p>
    </div>
    <div class="controls">
      {#if fixed === null}
        <label>Machine
          <Select wrap bind:value={review.choice}>
            <option value="">Choose a machine</option>
            {#each machines as machine (machine.id)}<option value={machine.id}>{machine.name}</option>{/each}
          </Select>
        </label>
      {:else}
        <span class="machine">{fixed.name}</span>
      {/if}
      <FormButton reflow size="sm" tone="secondary" aria-disabled={target === ''} busy={current?.result === null} onclick={() => void review.refresh(target, load)}>
        {current?.result === null ? 'Reading…' : result === null ? 'Read plan' : 'Read again'}
      </FormButton>
    </div>
  </div>

  {#if result !== null && result.ok}
    {@const plan = result.value}
    {@const ports = plan.publishedPortOverlap}
    {@const advertised = plan.composeAdvertisement}
    {@const form = plan.installForm}
    <div class="report">
      <div class="observations">
        <h5>{plan.machineName}</h5>
        <p class="scope">Host sockets, available storage, binding paths and machine policy are unchecked.</p>
        <dl>
          <dt>Machine ID</dt><dd><code>{plan.machineId}</code></dd>
          <dt>Monitored state</dt><dd>{plan.monitoredStatus}<p class="time">Hub device record read at <time datetime={plan.machineRecordReadAt}>{timestamp(plan.machineRecordReadAt)}</time></p></dd>
          <dt>Docker published ports</dt>
          <dd>
            {#if ports.state === 'observed'}
              {#if ports.value.overlaps.length > 0}
                <ul>
                  {#each ports.value.overlaps as overlap (`${portName(overlap)}-${overlap.container}`)}
                    <li><code>{portName(overlap)}</code> is reported by {overlap.container}</li>
                  {/each}
                </ul>
              {:else if ports.value.complete}
                No matching Docker-published port was reported.
              {/if}
              {#if !ports.value.complete}<p>One or more Docker bindings could not be read.</p>{/if}
            {:else}
              {@const step = readStep(ports.code, plan.machineId)}
              <p>{ports.state === 'refused' ? 'Read refused' : 'Unknown'} · {explain(ports.code)} <code>{ports.code}</code></p>
              {#if step !== null}<p class="next"><SetupStep {step} /></p>{/if}
            {/if}
            {#if ports.readAt !== null}<p class="time">Hub inventory read at <time datetime={ports.readAt}>{timestamp(ports.readAt)}</time></p>{/if}
          </dd>
          <dt>Compose advertisement</dt>
          <dd>
            {composeLabel}
            {#if advertised.state !== 'observed'} <code>{advertised.code}</code>{/if}
            {#each composeGuide(plan.machineId, plan.guidance, advertised) as line, index (index)}
              <p class="next">{#if 'step' in line}<SetupStep step={line.step} />{:else}{line.text}{/if}</p>
            {/each}
            {#if advertised.readAt !== null}<p class="time">Hub targets read at <time datetime={advertised.readAt}>{timestamp(advertised.readAt)}</time></p>{/if}
          </dd>
          <dt>Compose file</dt>
          <dd>
            {#if form.state === 'observed'}
              {formSummary(form.value)}
            {:else}
              {form.state === 'refused' ? 'Read refused' : 'Unknown'} · {explain(form.code)} <code>{form.code}</code>
            {/if}
          </dd>
          <dt>Open to the network</dt>
          <dd>{plan.defaultInstall.needsOpenToNetwork ? 'Required · machine setting unchecked' : 'No requirement listed by the recipe'}</dd>
        </dl>
      </div>
      <div class="recipe">
        <h5>{plan.entryName} recipe</h5>
        <p class="time">Catalogue read at <time datetime={plan.recipeReadAt}>{timestamp(plan.recipeReadAt)}</time></p>
        <dl>
          <dt>Revision</dt><dd><code>{plan.recipeRevision}</code></dd>
          <dt>Image digests</dt>
          <dd>
            {#each plan.imageDigests as digest (digest)}<p><code>{digest}</code></p>{:else}None listed{/each}
          </dd>
          {#if plan.requirements === null}
            <dt>Declared requirements</dt><dd>Unknown · the recipe requirements could not be read.</dd>
          {:else}
            <dt>Published ports</dt><dd>{plan.requirements.publishedPorts.map(portName).join(', ') || 'None listed'}</dd>
            <dt>Declared volumes</dt><dd>{plan.requirements.volumes.join(', ') || 'None listed'}</dd>
            <dt>Declared bind mounts</dt><dd>{plan.requirements.bindMountCount}</dd>
          {/if}
          <dt>Environment binding names</dt><dd>{plan.bindingNames.join(', ') || 'None listed'}</dd>
          <dt>Default request</dt>
          <dd>{plan.defaultInstall.refusal === 'GENERATED_NEEDS_DIGEST'
            ? 'Requires an exact listed image digest'
            : plan.defaultInstall.reason ?? (plan.defaultInstall.refusal === null ? 'No recipe-level refusal reported' : 'Refused')}</dd>
        </dl>
      </div>
    </div>
  {:else if result !== null && !result.ok}
    <p role="alert">{result.error.message}</p>
  {:else if current?.result === null}
    <p role="status">Reading the recipe and machine observations…</p>
  {/if}
</section>

<style>
  .preview {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-3);
    border-block: var(--border-thin) solid var(--border-subtle);
    padding-inline: 0;
  }

  .heading,
  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-2) var(--space-3);
  }

  .heading {
    justify-content: space-between;
  }

  .controls {
    min-inline-size: 0;
    flex-shrink: 0;
    max-inline-size: 100%;
  }

  .controls label {
    display: grid;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .machine {
    align-self: center;
  }

  .report {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
    min-inline-size: 0;
  }

  .recipe {
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  h4,
  h5 {
    margin: 0;
    color: var(--text);
    font-size: var(--text-sm);
  }

  h4 {
    font-size: var(--text-md);
  }

  p,
  dl,
  ul,
  dd {
    margin: 0;
  }

  p,
  dt,
  dd,
  label {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  dl {
    display: grid;
    grid-template-columns: minmax(0, 7.5rem) minmax(0, 1fr);
    gap: var(--space-2) var(--space-3);
    margin-block-start: var(--space-2);
  }

  dt {
    color: var(--text);
    font-weight: var(--weight-medium);
  }

  ul {
    padding-inline-start: var(--space-4);
  }

  code,
  dd {
    overflow-wrap: anywhere;
  }

  .time {
    margin-block-start: var(--space-1);
    font-size: var(--text-xs);
  }

  .next {
    margin-block-start: var(--space-1);
  }
  @container (max-width: 24rem) {
    dl {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-1);
    }

    dt {
      margin-block-start: var(--space-2);
    }
  }
</style>
