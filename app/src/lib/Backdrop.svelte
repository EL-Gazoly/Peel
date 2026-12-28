<script lang="ts">
  // The splash art behind a screen. One picture at a time, so only one is in memory;
  // without it the plain background shows.
  import { imageUrl } from "../bridge";

  let { champion }: { champion: string } = $props();
  // "champion/Kaisa" -> "splash/Kaisa".
  const splash = $derived(champion.startsWith("champion/") ? champion.replace("champion/", "splash/") : "");
  let failed = $state("");
</script>

{#if splash && failed !== splash}
  <div class="backdrop" aria-hidden="true">
    {#key splash}<img src={imageUrl(splash)} alt="" onerror={() => (failed = splash)} />{/key}
  </div>
{/if}

<style>
  /* Scrolls with the page: a layer fixed to the window costs about 30 MB in WebKit. */
  .backdrop {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: min(100%, 100vh);
    z-index: -1;
    pointer-events: none;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 0;
  }
  /* Darker towards the edges and the foot, where the columns and lists are. */
  .backdrop::after {
    content: "";
    position: absolute;
    inset: 0;
    background:
      linear-gradient(180deg, transparent 16%, color-mix(in srgb, var(--bg) 60%, transparent) 48%, var(--bg) 96%),
      linear-gradient(90deg, color-mix(in srgb, var(--bg) 72%, transparent), transparent 28%, transparent 72%, color-mix(in srgb, var(--bg) 72%, transparent));
  }
</style>
