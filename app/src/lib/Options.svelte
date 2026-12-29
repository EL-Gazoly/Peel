<script lang="ts">
  // What can fill each later place in the build, and when.
  import type { Slot } from "../types";
  import Picture from "./Picture.svelte";

  let { slots }: { slots: Slot[] } = $props();

  type Option = Slot["options"][number];
  // Only OP.GG says how often an item is built, whoever has the most games.
  const numbers = (o: Option) => {
    const games = `${o.games.toLocaleString("en-US")} games`;
    if (o.pick_rate === null) return [`${o.source}: ${o.win_rate}% won, ${games}`];
    if (o.source === "OP.GG") return [`OP.GG: ${o.win_rate}% won, ${o.pick_rate}% build it, ${games}`];
    return [`${o.source}: ${o.win_rate}% won, ${games}`, `OP.GG: ${o.pick_rate}% build it`];
  };
</script>

<div class="slots">
  {#each slots as slot (slot.label)}
    <div class="slot">
      <h3>{slot.label}</h3>
      <ul>
        {#each slot.options as option (option.item.id)}
          <li class={["option", { here: option.here }]}>
            <Picture image={option.item.image} name={option.item.name} size="face" />
            <div>
              <p class="name">{option.item.name}{option.here ? " (this game)" : ""}</p>
              {#if option.when}<p>{option.when}</p>{/if}
              {#each option.win_rate === null ? ["Too few games in this place to give numbers."] : numbers(option) as line (line)}
                <p class="caption">{line}</p>
              {/each}
              {#each option.notes as note (note)}<p class="caption">{note}</p>{/each}
            </div>
          </li>
        {/each}
      </ul>
    </div>
  {/each}
</div>

<style>
  .slots {
    display: grid;
    grid-template-columns: repeat(auto-fill, min(100%, 272px));
    gap: var(--space-2) var(--space-3);
  }
  h3 {
    color: var(--accent);
    margin-bottom: var(--space-1);
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .option {
    display: flex;
    gap: var(--space-1);
    min-height: var(--space-5);
  }
  .here :global(.picture) {
    box-shadow: 0 0 0 2px var(--accent2);
  }
  .here .name {
    font: var(--type-strong);
  }
</style>
