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
  .backdrop {
    position: fixed;
    inset: 0;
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
      linear-gradient(180deg, transparent 16%, rgb(10 16 32 / 0.6) 48%, var(--bg) 96%),
      linear-gradient(90deg, rgb(10 16 32 / 0.72), transparent 28%, transparent 72%, rgb(10 16 32 / 0.72));
  }
</style>
