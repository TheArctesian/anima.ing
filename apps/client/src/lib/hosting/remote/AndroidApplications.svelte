<script lang="ts">
  import { usePage } from '$lib/page/workspace/context';
  const panelPage = usePage();
  import { onMount, tick } from 'svelte';
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { androidWorkload, type Action, type Recipe, type Run } from '$lib/desktop/runner/workload';

  let { origin, catalogue = false }: { origin: string; catalogue?: boolean } = $props();
  const recipes = {
    valkey: { title: 'Valkey 9.0.8', detail: 'Store up to 256 keys. Use GET, PUT or DELETE at /v1/store/{key}.' },
    caddy: { title: 'Caddy 2.11.9', detail: 'Serve one file. Use PUT to replace it and GET to read it at /v1/site.' },
  };
  let run = $state<Run>();
  let review = $state<Recipe>();
  let busy = $state(false);
  let error = $state('');
  const active = $derived(run && !['stopped', 'failed'].includes(run.state) ? run.name : '');
  const local = $derived(active === 'valkey' || active === 'caddy');
  const changing = $derived(busy || run?.state === 'starting' || run?.state === 'stopping');
  const canAdd = $derived(!active || ((local || (active === 'linux' && run?.linuxEnabled)) && run?.state === 'running' && !!run.running));
  const rows = $derived((catalogue ? run?.bundled : run?.installed) ?? []);
  let revision = 0;
  const id = $props.id();
  let panel = $state<HTMLElement>();

  async function changeReview(name: Recipe, open: boolean) {
    review = open ? name : undefined;
    error = '';
    await tick();
    document.getElementById(`${id}-review-${name}`)?.focus();
  }

  async function confirm(name: Recipe, installed: boolean) {
    // Keep focus in the panel while the review buttons are gone, unless the user moves on.
    panel?.focus({ preventScroll: true });
    await update(installed ? `remove-${name}` : `deploy-${name}`);
    await tick();
    if (!panel || document.activeElement !== panel) return;
    const retry = document.getElementById(`${id}-review-${name}`);
    (retry ?? panel.querySelector<HTMLElement>('a'))?.focus();
  }

  async function update(action: Action = 'apps') {
    if (busy) return;
    const request = ++revision;
    if (action !== 'apps') {
      busy = true;
      error = '';
      review = undefined;
    }
    try {
      if (action !== 'apps') await androidWorkload(origin, action);
      const result = await androidWorkload(origin, 'apps');
      if (revision === request) run = result;
    } catch {
      if (request !== revision) return;
      if (action === 'apps') run = undefined;
      else error = 'Could not complete the change. Check the hub connection and try again.';
    } finally {
      if (request === revision) busy = false;
    }
  }

  // A confirmed stop removes the control. Leave focus alone if the user has moved on.
  $effect.pre(() => {
    if (active !== 'remote' && panel?.querySelector('[data-stop-remote]:focus')) panel.focus({ preventScroll: true });
  });

  onMount(() => {
    void update();
    const timer = window.setInterval(() => {
      if (panelPage.active && !document.hidden && run && active) void update();
    }, 2000);
    return () => {
      revision++;
      window.clearInterval(timer);
    };
  });
</script>

{#if run && (run.bundled?.length || run.installed?.length)}
  <section bind:this={panel} tabindex="-1" aria-label="Android applications">
    <h2>On this Android device</h2>
    <p>Valkey and Caddy can run alongside Alpine jobs. The paired hub can send up to 64 KiB per request on port 47102.</p>
    {#if active}<p role="status">{active === 'remote' ? 'Remote deployments' : local ? 'Local applications' : active === 'linux' ? 'Alpine jobs' : active}{run.running?.length ? ' · ' + run.running.join(', ') : ''}{run.linuxEnabled && active !== 'linux' ? ' · Alpine jobs' : ''} · {run.state} · {run.completed} completed</p>{/if}
    {#if active === 'remote'}
      <FormButton reflow data-stop-remote busy={busy || run.state === 'stopping'} onclick={() => update('stop')}>Stop remote deployments and all workloads</FormButton>
    {/if}
    {#if run.state === 'failed'}<p role="alert">{run.name} failed. Check device resources and try again.</p>{/if}
    {#if run.changeFailed}<p role="alert">The last change failed. Check the running apps and device resources.</p>{/if}
    {#if error}<p role="alert">{error}</p>{/if}
    {#each rows as name (name)}
      {@const installed = run.installed?.includes(name)}
      <div class="recipe">
        <div>
          <strong>{recipes[name].title}</strong>
          <p>{recipes[name].detail}</p>
        </div>
        {#if active === 'remote' && run.running?.includes(name)}
          <span>Running remotely</span>
        {:else if local && (run.running?.includes(name) ?? active === name)}
          <FormButton disabled={changing} onclick={() => update(run?.running ? `stop-${name}` : 'stop')}>Stop</FormButton>
        {:else if catalogue && installed}
          <a href={resolve('/hosting')}>Manage in Applications</a>
        {:else if review === name && (installed ? !active : canAdd)}
          <p id="{id}-warning-{name}">{installed ? 'Removal deletes all saved data for this app on this device.' : 'Install the bundled program and start it now. Stopping keeps its data on this device.'}</p>
          <FormButton id="{id}-review-{name}" aria-describedby="{id}-warning-{name}" onclick={() => changeReview(name, false)}>Cancel</FormButton>
          <FormButton tone={installed ? 'danger' : 'primary'} disabled={busy}
            aria-describedby="{id}-warning-{name}" onclick={() => confirm(name, !!installed)}>
            {installed ? 'Delete app and data' : 'Install and start'}
          </FormButton>
        {:else}
          {#if installed && run.bundled?.includes(name)}
            <FormButton disabled={changing || !canAdd} onclick={() => update(`start-${name}`)}>Start</FormButton>
          {/if}
          <FormButton id="{id}-review-{name}" disabled={changing || (installed ? !!active : !canAdd)} onclick={() => changeReview(name, true)}>{installed ? 'Remove' : 'Review install'}</FormButton>
        {/if}
      </div>
    {:else}
      <a href={resolve('/hosting/catalogue')}>Browse Android applications</a>
    {/each}
  </section>
{/if}

<style>
  section { display: grid; grid-template-columns: minmax(0, 1fr); overflow-wrap: anywhere; gap: var(--space-3); padding: var(--space-4); }
  .recipe { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  .recipe > div { flex: 1 1 18rem; }
  p, h2 { margin: 0; }
  a { color: var(--accent); }
</style>
