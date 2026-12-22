<script lang="ts">
  /** The drawing of the app icon, without its tile. `open` moves the locked app away from the rest. */
  const { size, shaking = false }: { size: number; shaking?: boolean } = $props();
</script>

<svg class={{ shaking }} width={size} height={size} viewBox="0 0 600 600" aria-hidden="true">
  <rect class="blue" width="172" height="172" rx="50" />
  <rect class="green" x="212" width="388" height="172" rx="50" />
  <rect class="red" y="212" width="172" height="388" rx="50" />
  <g class="locked">
    <rect class="gold" x="212" y="212" width="388" height="388" rx="104" />
    <path d="M406 294a70 70 0 0 1 34 131l22 73a22 22 0 0 1-21 28h-70a22 22 0 0 1-21-28l22-73a70 70 0 0 1 34-131z" />
  </g>
</svg>

<style>
  svg { display: block; overflow: visible; }
  .blue { fill: var(--modified); }
  .green { fill: var(--added); }
  .red { fill: var(--danger); }
  .gold { fill: var(--accent); }
  path { fill: var(--on-accent); }
  @media (prefers-reduced-motion: no-preference) {
    .shaking .locked { animation: shake 0.35s linear; }
    @keyframes shake {
      20%, 60% { transform: translateX(-26px); }
      40%, 80% { transform: translateX(26px); }
    }
  }
</style>
