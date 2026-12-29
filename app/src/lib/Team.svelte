<script lang="ts">
  import { appear } from "../motion";
  import type { Champ, Seat } from "../types";
  import Picture from "./Picture.svelte";

  let {
    seats,
    label,
    enemy = false,
    ask = null,
    abyss = false,
    jungle = false,
  }: { seats: Seat[]; label: string; enemy?: boolean; ask?: Champ | null; abyss?: boolean; jungle?: boolean } = $props();

  function words(seat: Seat): { image: string; name: string; under: string } {
    const asked = seat.support && !seat.champion && ask;
    if (asked) return { image: ask.image, name: `Ask for ${ask.name}`, under: `${seat.role}, not picked` };
    const name = seat.champion?.name ?? "Not picked";
    // The Howling Abyss assigns no roles.
    const under = seat.you ? (abyss ? "You" : `You, ${seat.role || "not assigned"}`) : seat.lane ? (jungle ? "Their jungler" : "Your lane") : seat.role;
    return { image: seat.champion?.image ?? "", name, under };
  }
</script>

<ul class={["team", { enemy }]} aria-label={label}>
  {#each seats as seat, i (i)}
    {const shown = $derived(words(seat))}
    <li class={{ you: seat.you, lane: seat.lane, ask: seat.support && !seat.champion }}>
      {#key shown.image}
        <span {@attach appear}><Picture image={shown.image} name={seat.champion?.name ?? ask?.name ?? "?"} size="portrait" round /></span>
      {/key}
      <div>
        <h3>{shown.name}</h3>
        {#if shown.under}<p class="muted">{shown.under}</p>{/if}
      </div>
    </li>
  {/each}
</ul>

<style>
  .team {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  /* Padded, not centred: centring 44 of words in 72 would leave the grid. */
  li {
    display: flex;
    align-items: flex-start;
    gap: var(--space-1);
    min-height: var(--seat);
    padding: 12px var(--space-2) 12px var(--space-1);
    border-radius: var(--radius);
    background: var(--card);
    box-shadow: inset 0 0 0 1px var(--line);
  }
  /* Theirs mirror ours: picture outward. */
  .enemy li {
    flex-direction: row-reverse;
    text-align: right;
    padding: 12px var(--space-1) 12px var(--space-2);
  }
  li > div {
    flex: 1;
    min-width: 0;
  }
  /* A name alone sits level with the middle of its picture. */
  li > div > h3:only-child {
    padding-top: 12px;
  }
  li.lane {
    box-shadow: inset 0 0 0 2px var(--enemy);
  }
  li.you {
    box-shadow:
      inset 0 0 0 2px var(--accent),
      0 0 20px color-mix(in srgb, var(--accent) 50%, transparent);
  }
  li.ask {
    box-shadow: none;
    outline: 2px dashed var(--support);
    outline-offset: -2px;
  }
  li.ask h3 {
    color: var(--support);
  }
</style>
