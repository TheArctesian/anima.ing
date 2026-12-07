<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';

  const directions = ['North', 'NorthEast', 'East', 'SouthEast', 'South', 'SouthWest', 'West', 'NorthWest'] as const;
  type ResizeDirection = (typeof directions)[number];
  const frame = getCurrentWindow();
  let visible = $state(false);

  onMount(() => {
    let active = true;
    let checking = false;
    let pending = false;
    const check = async (): Promise<void> => {
      if (checking) {
        pending = true;
        return;
      }
      checking = true;
      try {
        const [maximised, fullscreen] = await Promise.all([frame.isMaximized(), frame.isFullscreen()]);
        if (active) visible = !maximised && !fullscreen;
      } catch {
        if (active) visible = false;
      } finally {
        checking = false;
        if (active && pending) {
          pending = false;
          void check();
        }
      }
    };
    const listening = frame.onResized(() => void check());
    void listening.then(() => {
      if (active) void check();
    }, () => undefined);
    return () => {
      active = false;
      void listening.then((stop) => stop(), () => undefined);
    };
  });

  function resize(event: PointerEvent, direction: ResizeDirection): void {
    if (!event.isPrimary || event.button !== 0 || event.pointerType === 'touch') return;
    event.preventDefault();
    void frame.startResizeDragging(direction).catch(() => undefined);
  }
</script>

{#if visible}
  <div class="handles" aria-hidden="true">
    {#each directions as direction (direction)}
      <div role="presentation" data-direction={direction} onpointerdown={(event) => resize(event, direction)}></div>
    {/each}
  </div>
{/if}

<style>
  .handles {
    /* The frame leaves the interior scrollbar and the rest of the title strip usable. */
    --edge: 3px;
    --corner: 9px;

    position: fixed;
    inset: 0;
    z-index: calc(var(--layer-toast) + 1);
    pointer-events: none;
  }

  [data-direction] {
    position: absolute;
    pointer-events: auto;
  }

  [data-direction='North'],
  [data-direction='South'] {
    inset-inline: var(--corner);
    block-size: var(--edge);
    cursor: ns-resize;
  }

  [data-direction='East'],
  [data-direction='West'] {
    inset-block: var(--corner);
    inline-size: var(--edge);
    cursor: ew-resize;
  }

  /* Tauri's directions are physical, including when the document direction is rtl. */
  [data-direction='North'],
  [data-direction='NorthEast'],
  [data-direction='NorthWest'] { top: 0; }

  [data-direction='East'],
  [data-direction='NorthEast'],
  [data-direction='SouthEast'] { right: 0; }

  [data-direction='South'],
  [data-direction='SouthEast'],
  [data-direction='SouthWest'] { bottom: 0; }

  [data-direction='West'],
  [data-direction='NorthWest'],
  [data-direction='SouthWest'] { left: 0; }

  [data-direction='NorthEast'],
  [data-direction='SouthWest'] {
    inline-size: var(--corner);
    block-size: var(--corner);
    cursor: nesw-resize;
  }

  [data-direction='NorthWest'],
  [data-direction='SouthEast'] {
    inline-size: var(--corner);
    block-size: var(--corner);
    cursor: nwse-resize;
  }
</style>
