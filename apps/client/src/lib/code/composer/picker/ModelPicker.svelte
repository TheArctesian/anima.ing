<script lang="ts">
  import { getContext, tick, untrack } from 'svelte';
  import { HANDOFF, type Handoff } from '../run/handoff';
  import './picker.css';
  import ChoiceLabel from './popup/ChoiceLabel.svelte';
  import { menuPlace } from '../../kit/menu';
  import Tooltip from '../../kit/Tooltip.svelte';
  import { popover } from '$lib/motion/roles/transitions';
  import { isMac } from '$lib/platform/mac';
  import Control from '../Control.svelte';
  import IconButton from '../../kit/IconButton.svelte';
  import type { Can } from '../draft';
  import { EVERY, FAVOURITES, chosenModel, describeEffort, jumpKeys, litRow, modelKey, nextRow, nextTab, openingTab, pickModel, rowsOf } from './catalogue';
  import type { Catalogue, Choice, Model, Row } from './catalogue';
  import { composes, jumpLabel, popupIntent, searchIntent } from './keys';
  import EffortColumn from './popup/EffortColumn.svelte';
  import LocalActions from './popup/LocalActions.svelte';
  import { localPicker } from '../../mode/local.svelte';
  import SuggestLocal from './runtime/SuggestLocal.svelte';
  import RuntimeControls from './runtime/RuntimeControls.svelte';
  import ModelList from './popup/ModelList.svelte';
  import ModelsNotice from './popup/ModelsNotice.svelte';
  import PickerFooter from './popup/PickerFooter.svelte';
  import ProviderRail from './popup/ProviderRail.svelte';

  interface Props {
    draft?: import('./runtime/suggest').CodeDraft;
    chatOnly?: boolean;
    catalogue: Catalogue;
    value: Choice;
    onChange: (next: Choice) => void;
    /** When the picker cannot be used the trigger is dimmed, keeps focus and its tip says why. */
    can: Can;
    /** The shortcut that opens it, named in the trigger's tip: "⌘⇧M". */
    shortcut?: string;
    /** Open from the start, for the specimen page; a shortcut of the composer can set it too. */
    open?: boolean;
    /** A keyboard command can open the picker without going through the footer chip. */
    onEscape?: (() => void) | undefined;
    /** The edge of the trigger the popup lines up with: `end` in the wide footer, `start` in the resting row (03 B.6.4). */
    align?: 'start' | 'end';
    /** The footer's chip, or the small chip of the resting row. */
    size?: 'sm' | 'xs';
    /** The effort after the model's name as its word (the source's default) or as bars (03 A.3.1). */
    effortDisplay?: 'label' | 'bars';
    /** Left out, the favourites are shown and cannot be changed. */
    onFavourite?: (model: Model, favourite: boolean) => void;
    /** Asks for the models again, each time the popup opens (as T3's picker does) and from the notice's Retry. */
    onAsk?: (() => void) | undefined;
  }

  let { draft, chatOnly = false, catalogue, value, onChange, can, shortcut, onEscape, open = $bindable(false), align = 'start', size = 'sm', effortDisplay = 'label', onFavourite, onAsk }: Props = $props();
  const id = $props.id();
  const desktop = localPicker();
  const offeredHandoff = getContext<(() => Handoff | undefined) | undefined>(HANDOFF);
  const handoff = $derived(offeredHandoff?.());
  const mac = typeof navigator !== 'undefined' && isMac(navigator.userAgent);
  let root: HTMLElement | undefined;
  let panel: HTMLElement | undefined;
  let trigger = $state<HTMLButtonElement>();
  let rail = $state<ProviderRail>();
  let list = $state<ModelList>();
  let actions = $state<LocalActions>();
  let column = $state<EffortColumn>();
  const opening = (): string => (chatOnly ? EVERY : openingTab(catalogue, value));
  let tab = $state(untrack(opening));
  let query = $state('');
  let expanded = $state<readonly string[]>([]);
  let wanted = $state<string | null>(untrack(() => modelKey({ provider: value.provider, id: value.model })));
  let said = $state('');

  const model = $derived(chosenModel(catalogue, value));
  const provider = $derived(catalogue.providers.find((one) => one.id === value.provider));
  const chosen = $derived(modelKey({ provider: value.provider, id: value.model }));
  const summary = $derived(describeEffort(model, value, effortDisplay));
  const searching = $derived(query.trim() !== '');
  const notice = $derived(tab === 'local' && !searching ? catalogue.providers.find((one) => one.id === tab)?.notice : catalogue.notice ?? (searching ? undefined : catalogue.providers.find((one) => one.id === tab)?.notice));
  const rows = $derived(rowsOf(catalogue, { tab, query, expanded }));
  const lit = $derived(litRow(rows, wanted));
  const highlighted = $derived(rows.find((row) => row.key === lit));
  const local = $derived(highlighted?.kind === 'model' && highlighted.model.local ? highlighted.model : undefined);
  const jumps = $derived(new Map(jumpKeys(rows).map((key, index) => [key, jumpLabel(index, mac)])));
  const empty = $derived(tab === FAVOURITES && !searching ? 'No favorites yet' : 'No models found');
  const name = $derived(model?.label ?? 'Choose model');

  /* Each opening after the first drawing starts on its tab with an empty search, and focus goes to the search field. */
  let drawn = false;
  $effect(() => {
    if (open && drawn) untrack(() => {
      onAsk?.();
      void enter();
    });
    drawn = true;
  });

  async function enter(): Promise<void> {
    tab = opening();
    query = '';
    wanted = chosen;
    await tick();
    if (!matchMedia('(pointer: coarse)').matches) list?.focus();
  }

  function close(): void {
    open = false;
    trigger?.focus();
  }

  function toTab(next: string): void {
    tab = next;
    wanted = chosen;
    said = next === FAVOURITES ? 'Favorites' : (catalogue.providers.find((one) => one.id === next)?.name ?? '');
  }

  /* A pick keeps the popup open and moves focus to the levels of the picked model (03 A.2.5, docked). */
  async function pick(picked: Model): Promise<void> {
    if (!picked.can.can) return;
    if (chatOnly) {
      close();
      onChange(pickModel(value, picked));
      return;
    }
    if (picked.local) {
      wanted = modelKey(picked);
      await tick();
      actions?.focus();
      return;
    }
    if (modelKey(picked) !== chosen) onChange(pickModel(value, picked));
    said = `Model: ${picked.label}`;
    await tick();
    column?.focus();
  }

  function activate(row: Row | undefined): void {
    if (row === undefined) return;
    if (row.kind === 'model') void pick(row.model);
    else expanded = row.expanded ? expanded.filter((one) => one !== row.provider) : [...expanded, row.provider];
  }

  function onSearchKey(event: KeyboardEvent): void {
    if (composes(event)) return;
    const intent = searchIntent(event, { query, caret: list?.caret() ?? null, rail: !chatOnly && !searching });
    if (intent.to === 'type') return;
    event.preventDefault();
    if (intent.to === 'move') wanted = nextRow(intent.key, lit, rows);
    else if (intent.to === 'activate') activate(highlighted);
    else if (intent.to === 'rail') rail?.focus();
    else focusOptions(highlighted);
  }

  function focusOptions(row: Row | undefined): void {
    if (!chatOnly && row?.kind === 'model' && row.key !== chosen && row.model.can.can) void pick(row.model);
    else (actions ?? column)?.focus();
  }

  function onPopupKey(event: KeyboardEvent): void {
    if (composes(event)) return;
    const intent = popupIntent(event);
    if (intent.to === 'pass' || (chatOnly && intent.to === 'tab')) return;
    event.preventDefault();
    event.stopPropagation();
    if (intent.to === 'close' && onEscape) {
      const resume = onEscape;
      open = false;
      resume();
    } else if (intent.to === 'close') close();
    else if (intent.to === 'tab') {
      query = '';
      toTab(nextTab(catalogue, tab, intent.direction));
    } else activate(rows.find((row) => row.key === jumpKeys(rows)[intent.index]));
  }

  // A pointer press or a Tab out of the picker dismisses it. Keep it open across internal focus changes.
  function onOutside(event: PointerEvent | FocusEvent): void {
    const target = event.type === 'focusout' ? event.relatedTarget : event.target;
    if (open && target instanceof Node && root?.contains(target) === false) open = false;
  }

  function place(element: HTMLElement): void {
    panel = element;
    if (trigger === undefined) return;
    if (chatOnly && matchMedia('(width < 40rem)').matches) {
      element.style.insetInlineEnd = '';
      element.style.insetBlockStart = '';
      return;
    }
    const spot = menuPlace(
      trigger.getBoundingClientRect(),
      { width: element.offsetWidth, height: element.offsetHeight },
      { width: document.documentElement.clientWidth, height: document.documentElement.clientHeight },
      { side: 'above', align, gap: Number.parseFloat(getComputedStyle(element).marginBlockEnd) || 0 },
    );
    /* In Chat the width follows the lit row, so the popup holds on to the edge that meets its trigger. */
    if (chatOnly && align === 'end') element.style.insetInlineEnd = `${String(document.documentElement.clientWidth - spot.left - element.offsetWidth)}px`;
    else element.style.insetInlineStart = `${String(spot.left)}px`;
    element.style.insetBlockStart = `max(var(--code-composer-picker-titlebar), ${String(spot.top)}px)`;
  }
</script>

<svelte:document onpointerdown={onOutside} />
<svelte:window onresize={() => { if (open && panel !== undefined) place(panel); }} />

{#snippet chip()}
  <Control
    {size}
    open={open && can.can}
    aria-label={chatOnly ? 'Model, ' + name : [name, summary.detail].filter((part) => part !== '').join(', ')}
    aria-haspopup="dialog"
    aria-expanded={open && can.can}
    aria-controls="{id}-popup"
    aria-disabled={can.can ? undefined : 'true'}
    aria-describedby={can.can ? undefined : `${id}-why`}
    bind:element={trigger}
    onclick={() => { if (can.can) open = !open; }}
  >
    <ChoiceLabel {chatOnly} {provider} {name} {summary} {size} unavailable={model?.can.can === false} />
  </Control>
{/snippet}

<!-- The model and effort trigger of the composer and its popup (03 A.2, A.3, B.6.4): the rail of providers, the search
     and the list, the effort column, and a foot with the speed and the permissions. It opens over the trigger. -->
<span class="root" bind:this={root} onfocusout={onOutside}>
  <!-- The reason on the control itself: a tip describes its wrapper, and only while it shows. -->
  {#if !can.can}<span id="{id}-why" hidden>{can.reason}</span>{/if}
  <!-- T3 Code `ProviderModelPicker.tsx:275-281`: the model, the effort and the shortcut; ours gives the reason when it cannot open. -->
  <Tooltip text={can.can ? [name, summary.detail, shortcut ?? ''].filter((part) => part !== '').join(' · ') : can.reason}>{@render chip()}</Tooltip>
  {#if open && can.can}
    <div class="popup" data-chat-model={chatOnly || undefined} id="{id}-popup" role="dialog" aria-label="Model" tabindex="-1" onkeydown={onPopupKey} transition:popover={{ from: trigger }} {@attach place}>
      {#if chatOnly}<span class="dismiss"><IconButton label="Close model picker" icon="x" onclick={close} /></span>{/if}
      <div class="body" class:local={local !== undefined}>
        <div class="models">
          {#if !chatOnly && !searching && catalogue.providers.length > 0}
            <ProviderRail providers={catalogue.providers} {tab} onTab={toTab} onSearch={() => list?.focus()} bind:this={rail} />
          {/if}
          <ModelList
            {rows}
            {lit}
            {chosen}
            {jumps}
            {empty}
            grouped={tab === EVERY && !searching && catalogue.providers.length > 1}
            quietMarks={tab === FAVOURITES && !searching}
            {onSearchKey}
            onLight={(key) => (wanted = key)}
            onActivate={activate}
            {onFavourite}
            bind:query
            bind:this={list}
          >
            {#if draft && !chatOnly && tab === 'local' && !searching}
              <SuggestLocal {draft} models={catalogue.models} highlight={local?.id} onPick={(model) => void pick(model)} />
            {/if}
            {#if desktop && (chatOnly || tab === 'local' || local)}
              <RuntimeControls changes={desktop.changes} model={local?.id} bytes={local?.local?.facts?.bytes} loaded={local?.local?.facts?.loaded} />
            {/if}
          </ModelList>
        </div>
        {#if local}
          {#key local.id}
            <LocalActions canHandoff={handoff !== undefined} model={local} bind:this={actions} {close} {value} onCode={(localRunner, checked) => {
              if (open && local?.id === checked) {
                if (value.runningLocal && value.localRunner !== localRunner) handoff?.(localRunner, checked);
                else onChange({ ...pickModel(value, local), localRunner });
                close();
              }
            }} />
          {/key}
        {:else if !chatOnly}
          <EffortColumn {model} {value} {onChange} onSearch={() => list?.focus()} bind:this={column} />
        {/if}
      </div>
      <!-- Why the list is short, on a line of its own under the list with the whole reason, never inside a row. -->
      {#if notice !== undefined}<ModelsNotice {notice} onRetry={onAsk} />{/if}
      {#if !chatOnly && !local && tab !== 'local'}
        <PickerFooter {model} modes={catalogue.modes} {value} {onChange} />
      {/if}
      <span class="picker-announcement" role="status">{said}</span>
    </div>
  {/if}
</span>

<style>
  .root {
    display: inline-flex;
    min-inline-size: 0;
  }

  /* A picker that cannot be used: dimmed as a disabled chip is, but it keeps focus so that its tip can say why. */
  .root :global(.chip[aria-disabled='true']),
  .root :global(.chip[aria-disabled='true']:hover) {
    background: none;
    color: var(--text-tertiary);
    cursor: not-allowed;
  }

  .popup {
    display: flex;
    position: fixed;
    z-index: var(--layer-popover);
    flex-direction: column;
    max-inline-size: calc(100vw - var(--space-8));
    max-block-size: calc(100vh - max(var(--space-8), var(--code-composer-picker-titlebar)));
    margin-block-end: var(--space-1);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--code-composer-picker-surface);
    box-shadow: var(--elevation-2);
    color: var(--text);
    font-family: var(--font-ui);
  }

  /* One height, so a model with more options never changes the size of the popup; a short window makes it smaller
     and keeps the foot (03 A.2.2). */
  .body {
    display: flex;
    min-block-size: 0;
    block-size: var(--code-composer-picker-body);
    overflow: hidden;
    border-start-start-radius: var(--radius-md);
    border-start-end-radius: var(--radius-md);
  }

  .body.local { border-radius: var(--radius-md); }

  .models {
    display: flex;
    inline-size: var(--code-composer-picker-list);
    min-inline-size: 0;
    min-block-size: 0;
  }

  /* A line between the rail and the list, only while the rail shows (03 A.2.4). */
  .models > :global(.rail + .column) {
    border-inline-start: var(--border-thin) solid var(--code-composer-picker-line);
  }

  /* Under 640 px the columns stack: the list 224 px high, the effort column under it (03 A.2.2). */
  @media (width < 40rem) {
    .popup { inline-size: calc(100vw - var(--space-8)); }
    .body { flex-direction: column; block-size: auto; }

    .models {
      flex: none;
      inline-size: 100%;
      block-size: var(--code-composer-picker-list-short);
    }
  }
</style>
