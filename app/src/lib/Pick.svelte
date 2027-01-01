<script lang="ts">
  // The answer: the pick on the splash art, the verdict beside it, then the other choices.
  import { freshness } from "../freshness.js";
  import { others, rates } from "../matchup.js";
  import { appear } from "../motion";
  import type { View } from "../types";
  import Cards from "./Cards.svelte";

  let { view }: { view: View } = $props();
  const pick = $derived(view.pick);
  const best = $derived(pick.best);
  const sources: Record<string, string> = { ai: "Claude's choice", data: "From data and rules", aram: "From ARAM statistics", locked: "Locked in" };
  const fresh = $derived(freshness(view.patch, best?.games));
</script>

<section class="hero" aria-label="Your pick">
  <div class="who scrim">
    {#if best}
      {#key best.champion.id}<h2 class="name" {@attach appear}>{best.champion.name}</h2>{/key}
      {#each others(best).slice(0, 1) as reason (reason)}<p class="why">{reason}</p>{/each}
      <ul class="chips">
        {#if pick.source !== "aram" && view.mode !== "aram" && view.mode !== "mayhem"}
          {#each rates(best) as rate (rate.text)}<li class={{ low: rate.low }}>{rate.text}</li>{/each}
        {/if}
        {#if best.group}<li>Your <b>{best.group}</b> pick</li>{/if}
        <li class={{ low: fresh.low }}>{fresh.text}{fresh.low ? " Low data." : ""}</li>
      </ul>
      <p class={["caption source", { low: best.thin }]}>
        {sources[pick.source] ?? ""}{pick.thinking ? ". Asking Claude" : ""}{best.thin
          ? ". Partly reasoning from what the champions do, not statistics"
          : ""}
      </p>
    {:else}
      <h2>Your pick</h2>
      <p>{pick.message ?? "Nothing to suggest yet."}</p>
    {/if}
  </div>
  {#if view.verdict}
    <div class="call scrim">
      <p class="verdict">{view.verdict.title}</p>
      {#if view.verdict.why}<p class="why">{view.verdict.why}</p>{/if}
    </div>
  {/if}
</section>

{#if pick.others.length}
  <Cards
    title={pick.source === "aram" ? "On the bench" : "Or pick"}
    cards={pick.others}
    abyss={view.mode === "aram" || view.mode === "mayhem"}
  />
{/if}

<style>
  .hero {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: flex-end;
    align-content: flex-end;
    gap: var(--space-1);
    min-height: 176px;
  }
  /* Leaves the verdict its place beside it, and the buttons theirs above. */
  .who {
    flex: 0 1 512px;
  }
  .source {
    margin-top: var(--space-half);
  }
  :global(.app) .source.low {
    color: var(--warn);
  }
  .name {
    width: max-content;
    max-width: 100%;
    /* Room for the overhang of the last letter inside the clipped fill. */
    padding-right: var(--space-half);
  }
  :global(.app) .name {
    font: var(--type-hero);
    background: linear-gradient(90deg, var(--text) 40%, var(--accent));
    background-clip: text;
    -webkit-background-clip: text;
    color: transparent;
  }
  .call {
    margin-left: auto;
    text-align: right;
  }
  .verdict {
    font: var(--type-display);
    color: var(--accent);
  }
  .why {
    font: var(--type-body-large);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin-top: var(--space-1);
  }
  .chips li {
    padding: var(--space-half) var(--space-2);
    border-radius: var(--space-2);
    box-shadow: inset 0 0 0 1px var(--line);
    background: var(--card);
  }
  .chips li.low {
    color: var(--warn);
  }
</style>
