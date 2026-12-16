<script lang="ts">
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { botsApi, type SignInSource } from '../../bots/api';
  import { programName } from '$lib/agent-threads/thread';
  import type { Destination } from './phone';
  import type { RecoveryScope } from '../../mobile/remote/recovery';

  let { target, machines, scope, selected = $bindable(''), busy = $bindable(false) }: {
    target: Destination;
    machines: ReadonlyMap<string, string>;
    scope: RecoveryScope;
    selected: string;
    busy: boolean;
  } = $props();
  const api = botsApi(useHub());
  let sources = $state.raw<SignInSource[]>([]);
  let chosen = $state('');
  let error = $state('');
  const name = $derived(programName(target.program));
  const label = (id: string) => machines.get(id) ?? id;

  const preference = $derived('source:' + target.device + ':' + target.program);
  let live = false;

  function choose(id: string) {
    chosen = id;
    selected = id;
    scope.saveDraft(preference, id || 'local');
    error = '';
  }

  onMount(() => {
    live = true;
    selected = '';
    busy = true;
    void api.sources(target.program).then((list) => {
      if (!live) return;
      busy = false;
      if (!list.ok) {
        error = 'Shared sign-ins are unavailable. You can still sign in on the node.';
        return;
      }
      sources = list.value.filter((s) => s.deviceId !== target.device && s.program === target.program
        && s.state === 'SIGNED_IN' && s.copy === 'PERMITTED');
      const preferred = scope.draft(preference);
      if (preferred === 'local') return;
      if (preferred && !sources.some((s) => s.deviceId === preferred)) {
        error = 'The previous sign-in is unavailable. Check your choice before starting.';
        return;
      }
      if (preferred) choose(preferred);
      else if (sources.length === 1 && sources[0]) choose(sources[0].deviceId);
    });
    return () => { live = false; busy = false; selected = ''; };
  });

</script>

{#if sources.length}
  <label>{name} sign-in
    <span class="computer">
      <span aria-hidden="true">{chosen ? label(chosen) : 'Sign in on ' + target.name}</span>
      <CodeIcon name="chevron-down" />
      <select disabled={busy} aria-label="Sign-in source" value={chosen} onchange={(event) => choose(event.currentTarget.value)}>
      <option value="">Sign in on {target.name}</option>
      {#each sources as item (item.deviceId)}
        <option value={item.deviceId}>Use {label(item.deviceId)}</option>
      {/each}
      </select>
    </span>
  </label>
  {#if chosen}
    <small>Programs here can use this sign-in until you stop the workspace.</small>
  {/if}
{:else if busy}
  <small>Checking shared sign-ins…</small>
{/if}
{#if error}<p role="alert">{error}</p>{/if}
