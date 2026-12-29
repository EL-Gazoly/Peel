<script lang="ts">
  import { onMount } from "svelte";
  import { subscribe } from "./bridge";
  import { appear, setMotion } from "./motion";
  import { hues, pictureFor } from "./pairs.js";
  import { skinPair } from "./skin.svelte";
  import type { Snapshot } from "./types";

  // "#strip" is the real one; "-test" and "-move" show sample lines for setting it up.
  const mode = location.hash.replace("#strip", "");
  const sample = {
    next: "Next: Lord Dominik's Regards (900)",
    lines: ["Dragon at 10:00: push your wave, then move", "Clicks and keys go to League, not to this box"],
  };
  const drag = mode === "-move" ? "" : undefined;
  let snapshot = $state<Snapshot | null>(null);
  const strip = $derived.by(() => {
    if (mode === "-test") return sample;
    if (mode === "-move") return { ...sample, lines: ["Drag me into place", "Then press Lock strip in Peel"] };
    return snapshot?.view.live?.strip ?? { next: null, lines: [] };
  });

  const skin = skinPair(() => pictureFor(snapshot?.view.live?.champion, snapshot?.view.live?.art));
  $effect(() => {
    document.documentElement.style.cssText = hues(snapshot?.view.live?.champion?.name, skin.pair);
  });
  $effect(() => setMotion(snapshot?.settings.animations ?? true));
  onMount(() => {
    subscribe((next) => (snapshot = next));
  });
</script>

<!-- Nothing to say, nothing drawn: the window stays clear. -->
{#if strip.next || strip.lines.length}
  <!-- Each element needs the mark: Tauri drags only by the one that was pressed. -->
  <div class="strip" data-tauri-drag-region={drag}>
    {#if strip.next}
      {#key strip.next}<p class="next" data-tauri-drag-region={drag} {@attach appear}>{strip.next}</p>{/key}
    {/if}
    {#each strip.lines as line (line)}<p data-tauri-drag-region={drag} {@attach appear}>{line}</p>{/each}
  </div>
{/if}

<style>
  :global(html.strip-window),
  :global(html.strip-window body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
    user-select: none;
  }
  .strip {
    box-sizing: border-box;
    height: 100vh;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    /* Solid, so that contrast holds over any game scene. */
    background: var(--strip-bg);
    /* A shadow, not a border: it takes no space, so the lines stay on the grid. */
    box-shadow: inset 0 0 0 1px var(--line);
    border-radius: var(--radius);
    color: var(--text);
    font: var(--type-body-large);
    font-variant-numeric: tabular-nums;
  }
  p {
    align-self: stretch;
    margin: 0;
    text-align: center;
    white-space: nowrap;
  }
  .next {
    font: var(--type-title);
    color: var(--accent);
  }
</style>
