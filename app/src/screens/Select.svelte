<script lang="ts">
  import Lane from "../lib/Lane.svelte";
  import Pick from "../lib/Pick.svelte";
  import Runes from "../lib/Runes.svelte";
  import Support from "../lib/Support.svelte";
  import type { Snapshot } from "../types";

  let { snapshot }: { snapshot: Snapshot } = $props();
  const view = $derived(snapshot.view);
</script>

<div class="stack">
  <Lane {view} />
  <div class="columns">
    <div class="pick"><Pick {view} /></div>
    <div class="runes"><Runes {snapshot} /></div>
    <div class="support"><Support {view} /></div>
  </div>
  <p class="caption">
    Patch {view.patch}.
    {view.games ? `${view.games.toLocaleString("en-US")} games behind the pick.` : "No game count for this pick."}
    {view.low_data ? "Low data." : ""}
  </p>
</div>

<style>
  /* One column, urgent first; two or three as the window widens. Widths are whole grid steps. */
  .columns {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  @container (min-width: 720px) {
    .columns {
      display: grid;
      /* The last column takes what rounding leaves, so the right edge stays aligned. */
      grid-template-columns: round(down, (100cqw - var(--space-2)) / 2, 8px) 1fr;
      grid-template-areas: "pick runes" "support runes";
      grid-template-rows: auto 1fr;
      align-items: start;
    }
    .pick {
      grid-area: pick;
    }
    .runes {
      grid-area: runes;
    }
    .support {
      grid-area: support;
    }
  }
  @container (min-width: 1104px) {
    .columns {
      grid-template-columns: repeat(2, round(down, (100cqw - 2 * var(--space-2)) / 3, 8px)) 1fr;
      grid-template-areas: "pick runes support";
      grid-template-rows: auto;
    }
  }
</style>
