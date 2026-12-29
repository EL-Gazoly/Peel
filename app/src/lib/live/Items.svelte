<script lang="ts">
  import { appear } from "../../motion";
  import type { Live } from "../../types";
  import Options from "../Options.svelte";
  import Picture from "../Picture.svelte";
  import Freshness from "../Freshness.svelte";

  let { items, patch, abyss = false }: { items: NonNullable<Live["items"]>; patch: string; abyss?: boolean } = $props();
  // Two potions are one line.
  const starter = $derived(
    [...new Map(items.starter.map((i) => [i.id, i])).values()].map((item) => ({
      item,
      count: items.starter.filter((i) => i.id === item.id).length,
    })),
  );
</script>

<section class="panel stack" aria-label="Items">
  <h2>Items</h2>
  {#if items.next}<h3 class="buy" {@attach appear}>{items.next}</h3>{/if}
  {#each items.notes as note (note)}<p>{note}</p>{/each}
  <!-- Of no use once the first item is in hand. -->
  {#if starter.length && !items.steps[0]?.owned}
    <h3>Starting items</h3>
    <ul class="row">
      {#each starter as { item, count } (item.id)}
        <li class="start">
          <Picture image={item.image} name={item.name} />
          {item.name}{count > 1 ? ` x${count}` : ""}
        </li>
      {/each}
    </ul>
    <h3>Build order</h3>
  {/if}
  <ul class="tight">
    {#each items.steps as step (step.item.id)}
      <li class="item">
        <Picture image={step.item.image} name={step.item.name} size="face" />
        <div>
          <p class={step.next ? "next" : ""}>{step.item.name}{step.owned ? " (owned)" : step.next ? " (next)" : ""}</p>
          {#if step.reason}<p>{step.reason}</p>{/if}
          {#if step.alternative}<p class="caption">Or the usual {step.alternative}.</p>{/if}
        </div>
      </li>
    {/each}
  </ul>
  {#if items.slots.length}<Options slots={items.slots} />{/if}
  <p class="caption">{abyss
      ? "Most built items in ARAM games."
      : `${items.source === "ai" ? "Claude's order" : "Most played build"}, adjusted to this game.`}</p>
  <Freshness {patch} games={items.games} />
</section>

<style>
  .item {
    display: flex;
    gap: var(--space-1);
    min-height: var(--space-5);
  }
  .start {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .next {
    font: var(--type-strong);
  }
  :global(.app) .buy {
    font: var(--type-title);
  }
</style>
