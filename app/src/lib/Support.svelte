<script lang="ts">
  import { appear } from "../motion";
  import type { View } from "../types";
  import Picture from "./Picture.svelte";
  import Freshness from "./Freshness.svelte";

  let { view }: { view: View } = $props();
  const support = $derived(view.support);
  const pair = $derived(view.pick.best && support.suggestions[0]);
</script>

<section class="panel stack" aria-label="Tell your support">
  <h2>Tell your support</h2>
  {#if pair && view.pick.best}
    <p>Suggested pair: {view.pick.best.champion.name} with {pair.champion.name}.</p>
  {/if}
  {#if support.suggestions.length}
    <ul class="tight">
      {#each support.suggestions as card (card.champion.id)}
        <li class="suggestion" {@attach appear}>
          <Picture image={card.champion.image} name={card.champion.name} size="portrait" />
          <div>
            <h3>{card.champion.name}</h3>
            {#each card.reasons as reason (reason)}<p>{reason}</p>{/each}
            {#if card.thin}<p class="warning">Reasoning, not statistics</p>{/if}
            <Freshness patch={view.patch} games={card.games} />
          </div>
        </li>
      {/each}
    </ul>
  {/if}
  {#if support.message}<p>{support.message}</p>{/if}
  {#if support.note}<p class="caption">{support.note}</p>{/if}
</section>

<style>
  .suggestion {
    display: flex;
    gap: var(--space-2);
    padding: var(--space-1) 0;
  }
</style>
