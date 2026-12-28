<script lang="ts">
  import type { Live } from "../../types";

  let { plan }: { plan: NonNullable<Live["plan"]> } = $props();
</script>

<section class="panel stack" aria-label="Game plan">
  <h2>Game plan</h2>
  <ul class="stack">
    {#each plan.lines as line (line)}<li>{line}</li>{/each}
  </ul>
  <p class="caption">{plan.source === "ai" ? "Claude's plan." : "From what these champions do."}</p>
</section>
