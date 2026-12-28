<script lang="ts">
  import type { Live } from "../../types";
  import Freshness from "../Freshness.svelte";

  let { plan, patch }: { plan: NonNullable<Live["plan"]>; patch: string } = $props();
</script>

<section class="panel stack" aria-label="Game plan">
  <h2>Game plan</h2>
  <ul class="stack lines">
    {#each plan.lines as line (line)}<li>{line}</li>{/each}
  </ul>
  <p class="caption">{plan.source === "ai" ? "Claude's plan." : "From what these champions do."}</p>
  <Freshness {patch} games={plan.games ?? undefined} />
</section>

<style>
  .lines li {
    border-left: 2px solid var(--line);
    padding-left: var(--space-1);
  }
</style>
