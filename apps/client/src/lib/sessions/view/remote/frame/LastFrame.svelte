<script lang="ts">
  interface Props {
    /** The picture that `lastFrame` took; it lives only in this tab's memory (RA-088). */
    frame: HTMLCanvasElement;
  }

  const { frame }: Props = $props();

  function show(element: HTMLElement) {
    element.append(frame);
    return () => {
      frame.remove();
    };
  }
</script>

<!-- Not a live display: the picture of one that stopped, faded by the scrim as the content behind a dialog is. -->
<div class="frame" aria-hidden="true" data-last-frame {@attach show}></div>

<style>
  .frame {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: var(--surface-base);
  }

  .frame :global(canvas) {
    position: absolute;
    inset: 0;
    inline-size: 100%;
    block-size: 100%;
    object-fit: contain;
  }

  /* The scrim of a modal (MAT-003): the picture stays readable as the place the session was, but is clearly not live. */
  .frame::after {
    content: '';
    position: absolute;
    inset: 0;
    background: var(--scrim);
  }
</style>
