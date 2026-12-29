<script lang="ts">
  import type { Goal, Review } from "../types";

  let { reviews, goal }: { reviews: Review[]; goal: Goal | null } = $props();
  const last = $derived(reviews[0]);
  const result = (review: Review) => (review.won === null ? "Result not seen" : review.won ? "Won" : "Lost");
  const score = (review: Review) => `${review.kills}/${review.deaths}/${review.assists}`;
  const day = (review: Review) =>
    new Date(review.started * 1000).toLocaleDateString(undefined, { day: "numeric", month: "short" });
</script>

{#if goal}
  <section class="panel stack" aria-label="Next game">
    <h2>Next game</h2>
    <p class="improve">{goal.text}</p>
    <p class="caption">{goal.why}</p>
  </section>
{/if}

<section class="panel stack" aria-label="Last game">
  <h2>Last game</h2>
  <h3 class="result">{last.champion}: {result(last)}</h3>
  <p>{score(last)} in {last.minutes} minutes, {last.creeps} minions.</p>
  {#if last.followed.length}
    <ul class="tight">
      {#each last.followed as line (line)}<li>{line}</li>{/each}
    </ul>
  {/if}
  {#if last.costs?.length}
    <ul class="tight">
      {#each last.costs as line (line)}<li>{line}</li>{/each}
    </ul>
  {/if}
  <p class="improve">{last.improve}</p>
</section>

{#if reviews.length > 1}
  <section class="panel stack" aria-label="Earlier games">
    <h2>Earlier games</h2>
    <ul class="tight">
      {#each reviews.slice(1) as review (review.started)}
        <li>
          <p>{day(review)}. {review.champion}: {result(review)}, {score(review)}.</p>
          <p class="caption">{review.improve}</p>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  :global(.app) .result {
    font: var(--type-display);
    color: var(--accent);
  }
  .improve {
    font: var(--type-strong);
  }
</style>
