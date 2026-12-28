<script lang="ts">
  import { appear } from "../motion";
  import type { View } from "../types";
  import Picture from "./Picture.svelte";
  import Freshness from "./Freshness.svelte";

  let { view }: { view: View } = $props();
  const pick = $derived(view.pick);
  const sources: Record<string, string> = { ai: "Claude's choice", data: "From data and rules", locked: "Locked in" };
  const group = (name: string) => (name ? `${name[0].toUpperCase()}${name.slice(1)} group` : "Outside your groups");
</script>

<section class="panel stack" aria-label="Your pick">
  <h2>Your pick</h2>
  {#if pick.best}
    {#key pick.best.champion.id}
      <div class="best" {@attach appear}>
        <Picture image={pick.best.champion.image} name={pick.best.champion.name} size="large" />
        <div>
          <p class="champion">{pick.best.champion.name}</p>
          <p class="caption">{group(pick.best.group)}. {sources[pick.source] ?? ""}{pick.thinking ? ". Asking Claude" : ""}</p>
        </div>
      </div>
    {/key}
    {#if pick.best.reasons.length}
      <ul class="tight">
        {#each pick.best.reasons as reason (reason)}<li>{reason}</li>{/each}
      </ul>
    {/if}
    <Freshness patch={view.patch} games={pick.best.games} />
    {#if pick.best.thin}
      <p class="warning">Low data: part of this is reasoning from what the champions do, not statistics.</p>
    {/if}
  {:else}
    <p>{pick.message ?? "Nothing to suggest yet."}</p>
  {/if}
  {#if pick.others.length}
    <ul class="tight" aria-label="Other choices">
      {#each pick.others as card (card.champion.id)}
        <li class="other">
          <Picture image={card.champion.image} name={card.champion.name} />
          <div>
            <p><span class="name">{card.champion.name}</span> <span class="caption">{group(card.group)}</span></p>
            {#if card.reasons[0]}<p>{card.reasons[0]}</p>{/if}
            <Freshness patch={view.patch} games={card.games} />
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .best {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1);
    border-radius: var(--space-1);
    background: var(--surface-active);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .champion {
    font: var(--type-display);
  }
  .other {
    display: flex;
    gap: var(--space-1);
    padding: var(--space-half) var(--space-1);
  }
  .name {
    font: var(--type-body-large);
  }
</style>
