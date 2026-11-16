<script lang="ts">
  // The Tiffin lockup (concept C, redrawn from `Tiffin recipe organizer logoleaf.png`): three stacked
  // tins with a handle on top, the lowercase "tiffin" wordmark and the leaf, all outlined paths
  // (only Barlow ships, so no live text). Follows the guideline: handle on top, tiers centred, flat
  // colour, no outline, shadow or gradient, never below 96px wide. Tins and wordmark use --brand
  // (cream in dark mode), the leaf uses --leaf. Each part is its own <g> so a replacement drawing
  // from the owner's Canva export is a paths-only swap.
  let { width = 120 }: { width?: number } = $props();
  const uid = $props.id();
</script>

<svg class="logo" viewBox="0 0 320 332" width={Math.max(width, 96)} role="img" aria-label="Tiffin">
  <g class="tins" fill="var(--brand)">
    <path d="M112 50 A48 8 0 0 1 208 50 V92 A48 8 0 0 1 112 92 Z M122 58 a4 4 0 0 1 8 0 v12 a4 4 0 0 1 -8 0 Z" fill-rule="evenodd" />
    <path d="M104 94 A56 10 0 0 0 216 94 V140 A56 10 0 0 1 104 140 Z M114 108 a4 4 0 0 1 8 0 v12 a4 4 0 0 1 -8 0 Z" fill-rule="evenodd" />
    <path d="M100 144 A60 10 0 0 0 220 144 V196 A60 10 0 0 1 100 196 Z M110 158 a4 4 0 0 1 8 0 v12 a4 4 0 0 1 -8 0 Z" fill-rule="evenodd" />
    <path d="M135 46 V16 Q135 6 145 6 H175 Q185 6 185 16 V46" fill="none" stroke="var(--brand)" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" />
  </g>
  <g class="wordmark" transform="translate(0 14)" fill="none" stroke="var(--brand)" stroke-width="16" stroke-linecap="round" stroke-linejoin="round">
    <path d="M24 238 V290 Q24 307.5 40 307.5 M11 254 H41" />
    <path d="M73 254 V307.5" />
    <path d="M117.5 307.5 V238 Q117.5 226 130 226 H137 M103 254 H137" />
    <path d="M177.5 307.5 V238 Q177.5 226 190 226 H197 M163.5 254 H197" />
    <path d="M227 254 V307.5" />
    <path d="M262 307.5 V254 M262 272 C262 258 272 254 285 254 C300 254 307.5 262 307.5 276 V307.5" />
    <circle cx="73" cy="229" r="8.5" fill="var(--brand)" stroke="none" />
    <circle cx="227" cy="229" r="8.5" fill="var(--brand)" stroke="none" />
  </g>
  <g class="leaf">
    <mask id="vein-{uid}">
      <rect width="320" height="332" fill="#fff" />
      <path d="M229 165 Q241 148 253 138" fill="none" stroke="#000" stroke-width="3.5" stroke-linecap="round" />
    </mask>
    <path d="M225 168 C222 148 234 132 262 128 C262 152 250 168 232 168 Z" fill="var(--leaf)" mask="url(#vein-{uid})" />
  </g>
</svg>

<style>
  .logo { display: block; height: auto; max-width: 100%; }
</style>
