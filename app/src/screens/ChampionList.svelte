<script lang="ts">
  // A named list of champions with a box to add one and a button to remove each.
  import Picture from "../lib/Picture.svelte";
  import { plain } from "../names.js";
  import type { Champ } from "../types";
  import ChampionInput from "./ChampionInput.svelte";

  let { title, ids, champions, change }: { title: string; ids: number[]; champions: Champ[]; change: (ids: number[]) => void } =
    $props();
  const byId = $derived(new Map(champions.map((c) => [c.id, c])));
  let typed = $state("");
  let problem = $state("");

  function add(champion: Champ) {
    change([...ids, champion.id]);
    typed = "";
    problem = "";
  }

  // Already in this list: nothing to add, and nothing wrong.
  function enter() {
    if (champions.some((c) => plain(c.name) === plain(typed))) typed = "";
    else problem = `No champion matches "${typed.trim()}".`;
  }
</script>

<div class="tight">
  <h3>{title}</h3>
  <ul class="row">
    {#each ids as id (id)}
      {const champion = $derived(byId.get(id))}
      <li>
        <Picture image={champion?.image ?? ""} name={champion?.name ?? "?"} />
        <span class="name">{champion?.name ?? `Unknown champion ${id}`}</span>
        <button aria-label="Remove {champion?.name ?? id} from {title}" onclick={() => change(ids.filter((i) => i !== id))}>✕</button>
      </li>
    {/each}
  </ul>
  <ChampionInput bind:value={typed} {champions} label="Add to {title}" placeholder="Add a champion" taken={ids} pick={add} {enter} />
  {#if problem}<p class="warning" role="status">{problem}</p>{/if}
</div>

<style>
  li {
    width: 200px;
    justify-content: space-between;
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-half) var(--space-half) var(--space-half) var(--space-1);
    border-radius: var(--space-half);
    background: var(--card-active);
  }
  li button {
    width: var(--icon);
    padding: 0;
  }
  .name {
    margin-right: auto;
  }
  li button {
    height: var(--icon);
    box-shadow: none;
    background: transparent;
  }
</style>
