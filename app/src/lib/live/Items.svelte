<script lang="ts">
  import { appear } from "../../motion";
  import type { Live } from "../../types";
  import Picture from "../Picture.svelte";

  let { items }: { items: NonNullable<Live["items"]> } = $props();
</script>

<section class="panel stack" aria-label="Items">
  <h2>Items</h2>
  {#if items.next}<h3 {@attach appear}>{items.next}</h3>{/if}
  <ul class="tight">
    {#each items.steps as step (step.item.id)}
      <li class="item">
        <Picture image={step.item.image} name={step.item.name} />
        <div>
          <p class={step.next ? "next" : ""}>{step.item.name}{step.owned ? " (owned)" : step.next ? " (next)" : ""}</p>
          {#if step.reason}<p>{step.reason}</p>{/if}
          {#if step.alternative}<p class="caption">Or the usual {step.alternative}.</p>{/if}
        </div>
      </li>
    {/each}
  </ul>
  <p class="caption">Most played build, {items.games.toLocaleString("en-US")} games, adjusted to this game.</p>
</section>

<style>
  .item {
    display: flex;
    gap: var(--space-1);
    min-height: var(--space-5);
  }
  .next {
    font: var(--type-body-large);
  }
</style>
