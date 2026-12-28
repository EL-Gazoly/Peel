<script lang="ts">
  // A named list of champions with a box to add one and a button to remove each.
  import Picture from "../lib/Picture.svelte";
  import type { Champ } from "../types";

  let { title, ids, champions, change }: { title: string; ids: number[]; champions: Champ[]; change: (ids: number[]) => void } =
    $props();
  const byId = $derived(new Map(champions.map((c) => [c.id, c])));
  let problem = $state("");

  function add(input: HTMLInputElement) {
    const typed = input.value.trim().toLowerCase();
    if (!typed) return;
    const found = champions.find((c) => c.name.toLowerCase() === typed);
    problem = found ? "" : `No champion is called "${input.value.trim()}".`;
    if (!found) return;
    if (!ids.includes(found.id)) change([...ids, found.id]);
    input.value = "";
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
  <input list="champions" placeholder="Add a champion" aria-label="Add to {title}" onchange={(e) => add(e.currentTarget)} />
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
    background: var(--surface-active);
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
  input {
    width: 240px;
  }
</style>
