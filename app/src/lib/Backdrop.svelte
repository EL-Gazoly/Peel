<script lang="ts">
  // The splash art behind a screen. One picture at a time, so only one is in memory;
  // without it the plain background shows.
  import { imageUrl } from "../bridge";

  // `art` is the player's skin, when they wear one.
  let { champion, art = null }: { champion: string; art?: string | null } = $props();
  // "champion/Kaisa" -> "splash/Kaisa".
  const usual = $derived(champion.startsWith("champion/") ? champion.replace("champion/", "splash/") : "");
  let failed = $state<string[]>([]);
  // A chroma has no art of its own: the champion's usual art stands in.
  // Each failure is remembered, so two missing pictures do not take turns for ever.
  const splash = $derived([art, usual].find((picture) => picture && !failed.includes(picture)));
</script>

{#if splash}
  <div class="backdrop" aria-hidden="true">
    {#key splash}<img src={imageUrl(splash)} alt="" onerror={() => failed.push(splash)} />{/key}
  </div>
{/if}

<style>
  /* Scrolls with the page: a layer fixed to the window costs about 30 MB in WebKit. */
  .backdrop {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    /* No taller than the art itself at this width, or it is blown up and goes soft. */
    height: min(100%, 100vh, max(59vw, 480px));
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
