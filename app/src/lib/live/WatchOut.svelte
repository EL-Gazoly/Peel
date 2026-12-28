<script lang="ts">
  // The enemy abilities that matter most, in the game's own words.
  import { freshness } from "../../freshness.js";
  import type { Live } from "../../types";
  import Picture from "../Picture.svelte";

  let { list, patch, compact = false }: { list: Live["watch_out"]; patch: string; compact?: boolean } = $props();
</script>

<section class={["panel watch", { compact }]} aria-label="Watch out">
  <h2>Watch out</h2>
  <ul>
    {#each list as entry (entry.champion.name + entry.key)}
      <li>
        <Picture image={entry.image} name={entry.ability} size="face" />
        <div>
          <h3>{entry.ability} <span class="caption">{entry.champion.name}, {entry.key}</span></h3>
          <p>{entry.text}</p>
        </div>
      </li>
    {/each}
  </ul>
  {#if !compact}<p class="caption">{freshness(patch).text}</p>{/if}
</section>

<style>
  .watch {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(208px, 1fr));
    gap: var(--space-2);
  }
  li {
    display: flex;
    gap: var(--space-1);
  }
  /* In champion select it is one low band: the heading stands beside the two. */
  .compact {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--space-2);
    padding-block: var(--space-1);
  }
  /* Fixed widths, so that nothing lands between grid lines. */
  .compact h2 {
    width: 112px;
  }
  .compact ul {
    flex: 1;
    grid-template-columns: repeat(auto-fill, 272px);
  }
  li :global(.picture) {
    box-shadow: 0 0 0 2px var(--enemy);
  }
</style>
