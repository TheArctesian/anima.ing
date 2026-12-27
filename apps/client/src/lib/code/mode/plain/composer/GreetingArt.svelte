<script lang="ts">
  const viewBox = '0 0 128 52';
</script>

<svg aria-hidden="true" {viewBox} fill="none" stroke="currentColor" stroke-linejoin="round" stroke-linecap="round">
  <path d="M3 38C23 49 55 39 50 26C45 15 27 33 48 41Q64 47 84 30" stroke-width="1.5" stroke-dasharray="3 5" />
  <path d="M78 20L120 5L108 43L96 30L90 37V25Z" fill="var(--accent-tint)" stroke-width="2" />
  <path d="M90 37V25L120 5L96 30Z" fill="currentColor" />
  <path d="M69 8V16M65 12H73M118 37V43M115 40H121" stroke-width="1.5" />
</svg>

<style>
  svg {
    flex: none;
    inline-size: min(25cqi, 7rem);
    background: radial-gradient(ellipse closest-side, var(--accent-tint), transparent);
    color: var(--accent);
  }

  @container conversation (width < 22rem) {
    svg { display: none; }
  }
</style>
