<script lang="ts">
  let { scene }: { scene: number } = $props();
  const lines = Array.from({ length: 18 }, (_, i) => i);
</script>

<svg viewBox="0 0 200 144" fill="currentColor" aria-hidden="true">
  {#if scene === 0}
    <!-- Orchard -->
    <circle cx="147" cy="43" r="26" />
    <path d="M0 87Q85 62 200 107V144H0Z" />
    <g stroke="currentColor" fill="none">
      {#each lines.slice(0, 7) as n (n)}
        <path d={`M92 87 Q163 ${64 + n * 6} 204 ${62 + n * 7}`} />
      {/each}
    </g>
    {#each [22, 56, 90] as x, i (x)}
      <g transform={`translate(${x},82) scale(${1 - i * 0.14})`}>
        <path d="M-2 4L-3-32L-14-43L-3-36L0-61L2-41L14-55L2-34L2 4Z" />
        <path d="M-6-30C-33-30-24-61-14-65C-15-91 16-89 15-68C33-55 21-28 7-31L16-52L4-41L0-66L-5-40L-16-52Z" />
      </g>
    {/each}
    <g fill="none" stroke="var(--cloth)">
      {#each lines.slice(0, 10) as i (i)}
        <path d={`M${i * 14 - 20} 148 Q54 107 34 88 M${i * 10 + 122} 148 Q122 112 58 91`} />
      {/each}
    </g>
  {:else if scene === 1}
    <!-- Mountains reflected in a lake -->
    <circle cx="142" cy="42" r="22" />
    <path d="M0 74L27 51 40 58 78 10 96 41 102 36 133 75 175 45 200 64V85H0Z" />
    <path
      fill="var(--cloth)"
      d="M10 78L78 13 60 48 70 40 43 72 49 57ZM85 30L98 57 125 77 103 45 95 48ZM132 78L174 48 160 70 168 67 153 79Z"
    />
    {#each lines as n (n)}
      <path
        d={`M${n * 2} ${88 + n * 3.4}h${94 - n * 4 + 11 * Math.cos(n * 7)}m${16 + n * 1.4}h90`}
        stroke="currentColor"
        stroke-width={2.6 - n * 0.11}
      />
    {/each}
  {:else if scene === 2}
    <!-- Colonnade -->
    <circle cx="106" cy="73" r="30" />
    <path
      fill-rule="evenodd"
      d="M0 19L200 0V144H0ZM12 119H42V54A15 15 0 0 0 12 54ZM55 119H145V73A45 45 0 0 0 55 73ZM158 119H188V42A15 15 0 0 0 158 42Z"
    />
    {#each lines.slice(0, 7) as n (n)}
      <path d={`M${55 - n * 6} ${119 + n * 4}h${90 + n * 12}`} stroke="var(--cloth)" stroke-width="2" />
    {/each}
    <path d="M0 27L200 8M0 33L200 14" stroke="var(--cloth)" />
  {:else if scene === 3}
    <!-- Leaf study -->
    <g transform="translate(9 145) rotate(-4)">
      <path d="M0 0Q84-94 190-122" stroke="currentColor" stroke-width="2" fill="none" />
      {#each lines.slice(0, 8) as n (n)}
        <g transform={`translate(${n * 22 + 14},${-15 - 21 * n + n * n * 0.85}) rotate(${-42 + n * 4}) scale(${1 - n * 0.055})`}>
          <path d="M0 0Q-25-29 7-53Q23-22 0 0M0 2Q32-4 40 29Q9 30 0 2" />
          <path d="M0 0L6-43M0 2L32 24" stroke="var(--cloth)" />
        </g>
      {/each}
    </g>
  {:else if scene === 4}
    <!-- Celestial atlas -->
    <circle cx="98" cy="86" r="28" />
    <g fill="none" stroke="currentColor">
      {#each [38, 47, 61, 76, 94, 109] as r (r)}<circle cx="98" cy="86" {r} />{/each}
      <path d="M0 128L200 42M98 0V144M0 44L200 128" />
    </g>
    <circle cx="155" cy="64" r="10" /><circle cx="51" cy="26" r="6" />
    <circle cx="28" cy="115" r="8" /><circle cx="186" cy="120" r="5" />
  {:else}
    <!-- Headland -->
    <path
      d="M0 109L95 69 113 72 139 106 200 123V144H0ZM80 76L86 26H104L110 76ZM82 22L95 11 108 22ZM85 25H89V34H85ZM101 25H105V34H101Z"
    />
    <path d="M92 35H99V43H92ZM88 54H102V58H88Z" fill="var(--cloth)" />
    <path d="M85 28L0 5V45ZM105 28L200 7V44Z" opacity=".4" />
    {#each lines.slice(0, 10) as n (n)}
      <path d={`M0 ${108 + n * 5}l${84 + n * 3} -32 M125 ${69 + n * 5}q40 -9 75 1`} stroke="currentColor" fill="none" />
      <path d={`M0 ${112 + n * 5}l${84 + n * 3} -32`} stroke="var(--cloth)" />
    {/each}
  {/if}
</svg>
