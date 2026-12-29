<script lang="ts">
  import type { Build, Icon, ItemCost } from "../types";
  import Options from "./Options.svelte";
  import Picture from "./Picture.svelte";

  let { build, spells = [], abyss = false }: { build: Build; spells?: Icon[]; abyss?: boolean } = $props();
</script>

{#snippet items(list: ItemCost[], steps: boolean)}
  <ol class="line">
    {#each list as item, i (i)}
      {#if steps && i}<li class="then" aria-hidden="true">›</li>{/if}
      <li class="step" aria-label="{item.name}, {item.cost} gold">
        <Picture image={item.image} name={item.name} size="face" />
        <p class="caption">{item.cost.toLocaleString("en-US")}</p>
      </li>
    {/each}
  </ol>
{/snippet}

<section class={["panel build", { abyss }]} aria-label="Build for {build.champion.name}">
  {#if build.starter.length}
    <div>
      <h3>Start</h3>
      {@render items(build.starter, false)}
    </div>
  {/if}
  {#if spells.length}
    <div>
      <h3>Spells</h3>
      <ul class="line">
        {#each spells as icon (icon.id)}
          <li class="step" aria-label={icon.name}>
            <Picture image={icon.image} name={icon.name} size="face" />
            <p class="caption">{icon.name}</p>
          </li>
        {/each}
      </ul>
    </div>
  {/if}
  {#if build.order.length}
    <div>
      <h3>Build in this order</h3>
      {@render items(build.order, true)}
    </div>
  {/if}
  {#if build.notes.length}
    <div class="why">
      <h3>{build.source === "ai" ? "Claude's changes" : "Changed for this team"}</h3>
      <ul>
        {#each build.notes as note (note)}<li>{note}</li>{/each}
      </ul>
    </div>
  {/if}
  {#if build.slots.length}
    <div class="why"><Options slots={build.slots} /></div>
  {/if}
  {#if build.top}
    <div class="why">
      <h3>What the best players take</h3>
      <ul class="line">
        {#each [...build.top.keystones, ...build.top.items] as { icon, share } (icon.image)}
          <li class="step" aria-label="{icon.name}, in {share}% of games">
            <Picture image={icon.image} name={icon.name} size="face" round={icon.image.startsWith("rune/")} />
            <p class="caption">{share}%</p>
          </li>
        {/each}
      </ul>
      <p class="caption">
        Held at the end of {build.top.games} recent ranked games by Korea's top {build.champion.name} players, {build.top.win_rate}% won. Any opponent.
      </p>
    </div>
  {/if}
  {#if build.max_order.length}
    <div>
      <h3>{build.upgrade ? "Upgrade order" : "Max skills"}</h3>
      <ol class="line">
        {#each build.max_order as skill, i (skill.key)}
          {#if i}<li class="then" aria-hidden="true">›</li>{/if}
          <li class="skill" aria-label={skill.name ? `${skill.key}, ${skill.name}` : skill.key}>
            {#if skill.image}<Picture image={skill.image} name={skill.name} size="face" />{/if}
            <p class={["key", { alone: !skill.image }]}>{skill.key}</p>
          </li>
        {/each}
      </ol>
    </div>
  {/if}
  {#if abyss}<p class="caption muted from">Items and skill order from ARAM games.</p>{/if}
</section>

<style>
  .build {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-2);
    padding-block: var(--space-1);
  }
  .from,
  .why {
    flex-basis: 100%;
  }
  /* Four blocks spread apart would land off the grid. */
  .abyss {
    justify-content: flex-start;
    column-gap: var(--space-5);
  }
  h3 {
    color: var(--accent);
  }
  .line {
    flex-wrap: wrap;
    display: flex;
    align-items: flex-start;
    gap: var(--space-1);
  }
  .step {
    display: flex;
    flex-direction: column;
    align-items: center;
    width: var(--face);
  }
  .then {
    color: var(--muted);
    font: var(--type-name);
    padding-top: var(--space-1);
    width: var(--space-1);
    text-align: center;
  }
  .skill {
    position: relative;
  }
  /* The key in a corner of the ability, or on its own where there is no icon. */
  .key {
    position: absolute;
    right: calc(-1 * var(--space-half));
    bottom: calc(-1 * var(--space-half));
    width: var(--space-2);
    height: var(--space-2);
    border-radius: var(--space-half);
    background: var(--accent2);
    color: var(--on-accent);
    font: var(--type-caption);
    text-align: center;
  }
  .key.alone {
    position: static;
    width: var(--face);
    height: var(--face);
    font: var(--type-name);
    line-height: var(--space-5);
  }
</style>
