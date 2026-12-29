<script lang="ts">
  import type { View } from "../types";

  let { view }: { view: View } = $props();
</script>

{#if view.plan.length || view.lane.note}
  {const title = $derived(view.role === "jungle" ? "Game plan" : "Lane plan")}
  <section class="panel info" aria-label={title}>
    <h2>{title}</h2>
    <!-- The lane note says in one line what the plan says in four: one or the other. -->
    {#if view.lane.note && !view.plan.length}<p>{view.lane.note}</p>{/if}
    <ol>
      {#each view.plan as line (line.title)}
        <li>
          <h3>{line.title}</h3>
          <p>{line.text}</p>
        </li>
      {/each}
    </ol>
    <p class="caption">From what these champions do, not statistics.</p>
  </section>
{/if}

<style>
  .info {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  ol {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  li {
    border-left: 2px solid var(--line);
    padding-left: var(--space-1);
  }
</style>
