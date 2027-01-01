<script lang="ts">
  // A row of small champion cards: the other picks, or what to tell the support.
  import { others, rates } from "../matchup.js";
  import { appear } from "../motion";
  import type { Card } from "../types";
  import Picture from "./Picture.svelte";

  let {
    title,
    cards,
    support = false,
    abyss = false,
  }: { title: string; cards: Card[]; support?: boolean; abyss?: boolean } = $props();

  // The same line as `stats::ENOUGH_GAMES` in Rust.
  function behind(games: number): { text: string; low: boolean } {
    if (!games) return { text: "Reasoning only", low: true };
    const text = `${games.toLocaleString("en-US")} games`;
    return games < 200 ? { text: `${text}, low data`, low: true } : { text, low: false };
  }
</script>

<section class={["group", { support }]} aria-label={title}>
  <h2 class="tag">{title}</h2>
  <ul class="cards">
    {#each cards as card (card.champion.id)}
      {const count = $derived(behind(card.games))}
      <!-- Every reason is there on hover; the card shows the one that fits. -->
      <li class="card" title={card.reasons.join(" ")} {@attach appear}>
        <Picture image={card.champion.image} name={card.champion.name} size="face" round />
        <div class="words">
          <div class="top">
            <h3>{card.champion.name}</h3>
            <p class={["caption", { low: count.low }]}>{count.text}</p>
          </div>
          {#if !abyss}
            <ul class="rates">
              {#each rates(card) as rate (rate.text)}<li class={{ low: rate.low }}>{rate.text}</li>{/each}
            </ul>
          {/if}
          <!-- ARAM has no lanes; without a matchup number the reason is what there is. -->
          {#if (abyss || card.vs?.win_rate == null) && others(card)[0]}<p class="reason">{others(card)[0]}</p>{/if}
          {#if support && card.thin}<p class="caption reasoning">Reasoning, not statistics</p>{/if}
        </div>
      </li>
    {/each}
  </ul>
</section>

<style>
  .group {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-1);
    container-type: inline-size;
  }
  :global(.app) .tag {
    font: var(--type-name);
    color: var(--text);
    background: var(--scrim);
    border-radius: var(--radius-small);
    padding: 0 var(--space-1);
  }
  :global(.app) .support .tag {
    color: var(--support);
  }
  .cards {
    align-self: stretch;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1);
  }
  @container (min-width: 600px) {
    .cards {
      /* The last column takes what rounding leaves, so the right edge stays aligned. */
      grid-template-columns: repeat(2, round(down, (100cqw - 2 * var(--space-2)) / 3, 8px)) minmax(0, 1fr);
      gap: var(--space-2);
    }
  }
  .card {
    display: flex;
    gap: var(--space-1);
    padding: var(--space-1);
    min-height: 64px;
    border-radius: var(--radius);
    background: var(--card);
    box-shadow: inset 0 0 0 1px var(--line);
  }
  /* What the support is asked for first, marked as theirs and not yet picked. */
  .support .card:first-child {
    outline: 2px dashed var(--support);
    outline-offset: -2px;
  }
  .words {
    flex: 1;
    min-width: 0;
  }
  .top {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    justify-content: space-between;
    column-gap: var(--space-1);
  }
  .top p {
    padding-top: var(--space-half);
  }
  .rates {
    display: flex;
    flex-direction: column;
  }
  :global(.app) .rates .low {
    color: var(--warn);
  }
  :global(.app) .reasoning {
    color: var(--warn);
  }
  :global(.app) .top p.low {
    color: var(--warn);
  }
</style>
