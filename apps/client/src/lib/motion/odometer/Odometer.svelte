<script lang="ts">
  import { motionPreference } from '../preference';
  import { duration } from '../tokens';

  const { value }: { value: number | string } = $props();
  const preference = motionPreference();

  // Let long readings wrap between numbers while keeping each number together.
  const parts = $derived(String(value).split(/(\d+(?:,\d{3})*(?:\.\d+)?)/));

  // Integer places start at the right, fractional places at the decimal point.
  function places(number: string) {
    let place = number.split('.')[0]?.replaceAll(',', '').length ?? 0;
    return [...number].map((char) => {
      const digit = /\d/.test(char);
      if (digit) place -= 1;
      return { key: (digit ? '' : char) + String(place), text: char, digit };
    });
  }

  // The previous glyph is decorative. Only the current value contributes text.
  let easing: string | undefined;
  function roll(node: HTMLElement, initial: string) {
    let previous = initial;
    let playback: Animation | undefined;
    return {
      update(next: string) {
        if (next === previous) return;
        playback?.cancel();
        if (!preference.reduced && typeof node.animate === 'function') {
          easing ??= getComputedStyle(document.documentElement).getPropertyValue('--ease-enter').trim() || 'ease-out';
          node.dataset['previous'] = previous;
          playback = node.animate([{ translate: '0 100%' }, { translate: '0 0' }], {
            duration: duration.base,
            easing,
          });
        }
        previous = next;
      },
      destroy() {
        playback?.cancel();
      },
    };
  }
</script>

<span>
  {#each parts as part, index (index)}
    {#if index % 2 === 0}
      {part}
    {:else}
      <span class="number">
        {#each places(part) as glyph (glyph.key)}
          {#if glyph.digit}
            <span class="wheel"><span class="strip" use:roll={glyph.text}>{glyph.text}</span></span>
          {:else}
            {glyph.text}
          {/if}
        {/each}
      </span>
    {/if}
  {/each}
</span>

<style>
  .number {
    white-space: nowrap;
  }

  .wheel {
    display: inline-block;
    overflow: hidden;
    vertical-align: bottom;
    font-variant-numeric: tabular-nums;
  }

  .strip {
    display: inline-block;
    position: relative;
  }

  .strip::before {
    content: attr(data-previous) / '';
    position: absolute;
    inset-inline-start: 0;
    inset-block-end: 100%;
  }
</style>
