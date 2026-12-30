<script lang="ts">
  import Augments from "../lib/Augments.svelte";
  import Items from "../lib/live/Items.svelte";
  import Plan from "../lib/live/Plan.svelte";
  import Players from "../lib/live/Players.svelte";
  import WatchOut from "../lib/live/WatchOut.svelte";
  import { appear } from "../motion";
  import type { Snapshot } from "../types";

  let { snapshot, openSettings }: { snapshot: Snapshot; openSettings: () => void } = $props();
  const live = $derived(snapshot.view.live);
</script>

{#if !live}
  <section class="panel stack narrow" {@attach appear}>
    <h2>You are in a game</h2>
    <p>
      {snapshot.settings.live.review
        ? "Live help is off. Peel is only noting the game, for the review afterwards."
        : "Live help is off, so Peel is not reading the game."}
    </p>
    <p><button class="primary wide" onclick={openSettings}>Choose live help</button></p>
  </section>
{:else}
  <div class="stack">
    {#if live.champion}
      <div class="title scrim">
        {#key live.champion.id}<h2 class="name" {@attach appear}>{live.champion.name}</h2>{/key}
        {#if live.loading}<p class="caption">Loading screen: from champion select until the game reports.</p>{/if}
      </div>
    {/if}
    {#if live.message}<p class="panel">{live.message}</p>{/if}
    {#each live.notices as notice (notice)}<p class="warning">{notice}</p>{/each}
    {#if live.alerts.length}
      <section class="panel stack" aria-label="Now">
        <h2>Now</h2>
        <ul class="tight" role="status">
          {#each live.alerts as alert (alert.kind)}<li class="alert" {@attach appear}>{alert.text}</li>{/each}
        </ul>
      </section>
    {/if}
    {#if live.whereabouts?.length}
      <section class="panel stack" aria-label="Where they might be">
        <h2>Where they might be</h2>
        <ul class="tight">
          {#each live.whereabouts as at (at.role)}
            <li><strong>{at.role}, {at.champion}:</strong> {at.text}</li>
          {/each}
        </ul>
        <p class="caption">From kills, objectives and deaths. Peel cannot see the map.</p>
      </section>
    {/if}
    <div class="columns">
      {#if live.items}
        <Items items={live.items} patch={live.patch} abyss={live.abyss} />
      {:else if live.champion && !snapshot.settings.live.items}
        <!-- Champion select shows a build whatever the switch says, so its absence here needs saying. -->
        <section class="panel stack" aria-label="Items">
          <h2>Items</h2>
          <p>Item order is off in live help, so there is no build here or on the strip.</p>
          <p><button class="wide" onclick={openSettings}>Choose live help</button></p>
        </section>
      {/if}
      <div class="stack">
        {#if live.watch_out.length}<WatchOut list={live.watch_out} patch={live.patch} />{/if}
        {#if live.players.length}<Players players={live.players} />{/if}
      </div>
      {#if live.plan}<Plan plan={live.plan} patch={live.patch} />{/if}
      {#if live.augments.length}
        <Augments augments={live.augments} champion={live.champion?.name ?? "your champion"} />
      {/if}
    </div>
  </div>
{/if}

<style>
  .narrow {
    max-width: 640px;
  }
  .title {
    align-self: flex-start;
    margin-top: var(--space-5);
  }
  :global(.app) .name {
    font: var(--type-hero);
    padding-right: var(--space-half);
    background: linear-gradient(90deg, var(--text) 40%, var(--accent));
    background-clip: text;
    -webkit-background-clip: text;
    color: transparent;
  }
  .alert {
    font: var(--type-strong);
  }
  /* One column, then two or three; widths are whole grid steps. */
  .columns {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    align-items: start;
  }
  @container (min-width: 720px) {
    .columns {
      grid-template-columns: round(down, (100cqw - var(--space-2)) / 2, 8px) minmax(0, 1fr);
    }
  }
  @container (min-width: 1104px) {
    .columns {
      grid-template-columns: repeat(2, round(down, (100cqw - 2 * var(--space-2)) / 3, 8px)) minmax(0, 1fr);
    }
  }
</style>
