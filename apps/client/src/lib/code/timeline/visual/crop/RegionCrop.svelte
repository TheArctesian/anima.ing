<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { REPLY_PNG_BYTES_MAX, type ReplyImage } from '../images';
  import { between, cropImage, imagePoint, validRegion, type CroppedRegion, type ImageRegion } from './region';

  interface Props {
    image: ReplyImage;
    onCrop: (selected: CroppedRegion) => boolean;
    onCancel: () => void;
    actionLabel?: string;
    maxPngBytes?: number;
    onSuggest?: ((x: number, y: number, width: number, height: number) => Promise<ImageRegion | null>) | undefined;
  }

  const { image, onCrop, onCancel, onSuggest, actionLabel = 'Add region to chat', maxPngBytes = REPLY_PNG_BYTES_MAX }: Props = $props();
  let img = $state<HTMLImageElement>();
  let loaded = $state(false);
  let x = $state<number>();
  let y = $state<number>();
  let width = $state<number>();
  let height = $state<number>();
  let problem = $state('');
  let suggesting = $state(false);
  let drag: { id: number; point: { x: number; y: number } } | null = null;
  const region = $derived({
    x: x ?? -1, y: y ?? -1, width: width ?? -1, height: height ?? -1,
  });
  const valid = $derived(validRegion(region, image));

  $effect(() => {
    x = 0;
    y = 0;
    width = image.width;
    height = image.height;
  });

  function point(event: PointerEvent & { currentTarget: HTMLElement }): { x: number; y: number } {
    return imagePoint({ x: event.clientX, y: event.clientY }, event.currentTarget.getBoundingClientRect(), image);
  }

  function start(event: PointerEvent & { currentTarget: HTMLElement }): void {
    if (!loaded || suggesting || event.button !== 0 || drag !== null) return;
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    drag = { id: event.pointerId, point: point(event) };
    problem = '';
  }

  function move(event: PointerEvent & { currentTarget: HTMLElement }): void {
    if (drag?.id !== event.pointerId) return;
    ({ x, y, width, height } = between(drag.point, point(event)));
  }

  function end(event: PointerEvent & { currentTarget: HTMLElement }): void {
    move(event);
    if (drag?.id === event.pointerId) drag = null;
  }

  async function suggest(): Promise<void> {
    if (onSuggest === undefined || !valid || suggesting) return;
    const centerX = region.x + Math.floor(region.width / 2);
    const centerY = region.y + Math.floor(region.height / 2);
    problem = '';
    suggesting = true;
    try {
      const suggested = await onSuggest(centerX, centerY, image.width, image.height);
      if (suggested === null) problem = 'No element bounds found here. Try a different area.';
      else ({ x, y, width, height } = suggested);
    } catch (error) {
      problem = error instanceof Error ? error.message : 'Could not pick an element.';
    } finally {
      suggesting = false;
    }
  }

  function add(): void {
    if (img === undefined || !valid || !loaded) return;
    const selected = cropImage(img, region, maxPngBytes);
    if (selected === null) {
      problem = 'This crop could not be added. Try a smaller region.';
      return;
    }
    if (onCrop(selected) === false) problem = 'The selected chat could not accept this image.';
  }

  const percent = (part: number, full: number): string => `${100 * part / full}%`;
</script>

<section aria-label="Select image region">
  <!-- svelte-ignore a11y_no_static_element_interactions (Pointer selection has equivalent numeric inputs below.) -->
  <div class="drawing" onpointerdown={start} onpointermove={move} onpointerup={end} onpointercancel={() => { drag = null; }}>
    <img src={image.src} alt={image.alt} width={image.width} height={image.height} bind:this={img} draggable="false"
      onload={() => { loaded = true; }} onerror={() => { loaded = false; problem = 'The image could not be opened.'; }} />
    {#if valid}
      <span class="region" aria-hidden="true"
        style:left={percent(region.x, image.width)} style:top={percent(region.y, image.height)}
        style:width={percent(region.width, image.width)} style:height={percent(region.height, image.height)}></span>
    {/if}
  </div>

  <fieldset disabled={suggesting}>
    <legend>Region in image pixels</legend>
    <label>X <input type="number" min="0" max={image.width - 1} bind:value={x} /></label>
    <label>Y <input type="number" min="0" max={image.height - 1} bind:value={y} /></label>
    <label>Width <input type="number" min="1" max={image.width} bind:value={width} /></label>
    <label>Height <input type="number" min="1" max={image.height} bind:value={height} /></label>
  </fieldset>
  {#if problem !== ''}<p role="alert">{problem}</p>{/if}
  <div class="actions">
    {#if onSuggest !== undefined}
      <FormButton size="sm" disabled={!loaded || !valid || suggesting} onclick={() => { void suggest(); }}>Fit region to center element</FormButton>
    {/if}
    <FormButton size="sm" onclick={onCancel}>Cancel</FormButton>
    <FormButton size="sm" tone="primary" disabled={!loaded || !valid || suggesting} onclick={add}>{actionLabel}</FormButton>
  </div>
</section>

<style>
  section {
    display: grid;
    gap: var(--space-3);
    min-inline-size: 0;
  }

  .drawing {
    position: relative;
    justify-self: center;
    max-inline-size: 100%;
    overflow: hidden;
    cursor: crosshair;
    touch-action: none;
  }

  img {
    display: block;
    max-inline-size: 100%;
    block-size: auto;
    user-select: none;
  }

  .region {
    box-sizing: border-box;
    position: absolute;
    border: var(--border-focus) solid var(--focus-ring);
    box-shadow: 0 0 0 100vmax var(--scrim);
    pointer-events: none;
  }

  fieldset {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(var(--space-16), 1fr));
    gap: var(--space-2);
    min-inline-size: 0;
    margin: 0;
    padding: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
  }

  label {
    display: grid;
    min-inline-size: 0;
  }

  input {
    min-inline-size: 0;
    color: var(--text);
    background: var(--surface-base);
    font: inherit;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }

  p {
    margin: 0;
  }
</style>
