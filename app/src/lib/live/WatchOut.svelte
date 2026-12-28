<script lang="ts">
  import type { Live } from "../../types";
  import Picture from "../Picture.svelte";
  import Freshness from "../Freshness.svelte";

  let { list, patch }: { list: Live["watch_out"]; patch: string } = $props();
</script>

<section class="panel stack" aria-label="Watch out">
  <h2>Watch out</h2>
  <ul class="stack">
    {#each list as entry (entry.champion.name + entry.key)}
      <li class="entry">
        <Picture image={entry.champion.image} name={entry.champion.name} size="portrait" />
        <div>
          <h3>{entry.champion.name}: {entry.ability} ({entry.key})</h3>
          <p>{entry.text}</p>
        </div>
      </li>
    {/each}
  </ul>
  <Freshness {patch} />
</section>

<style>
  .entry {
    display: flex;
    gap: var(--space-2);
  }
</style>
