<script lang="ts">
  // What can fill each later place in the build, and when.
  import type { Slot } from "../types";
  import Picture from "./Picture.svelte";

  let { slots }: { slots: Slot[] } = $props();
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
              <p class="caption">
                {option.win_rate === null
                  ? "Too few games in this place to give numbers."
                  : `${option.win_rate}% won, ${option.pick_rate}% build it here, ${option.games.toLocaleString("en-US")} games`}
              </p>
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
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 256px), 1fr));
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
