<script lang="ts">
  // The 2 against 2 that every panel below is judging.
  import { send } from "../bridge";
  import { appear } from "../motion";
  import type { Champ, Card, View } from "../types";
  import Picture from "./Picture.svelte";

  let { view }: { view: View } = $props();

  const mine = $derived<[string, Champ | null][]>([
    ["Your ADC", view.pick.best?.champion ?? null],
    view.lane.my_support
      ? ["Your support", view.lane.my_support]
      : ["Suggested support", view.support.suggestions[0]?.champion ?? null],
  ]);
  const theirs = $derived<[string, Champ | null][]>([
    ["Their ADC", view.lane.enemy_adc],
    ["Their support", view.lane.enemy_support],
  ]);

  function correct(role: "adc" | "support", id: string) {
    send("set_lane", {
      adc: role === "adc" ? Number(id) : (view.lane.enemy_adc?.id ?? null),
      support: role === "support" ? Number(id) : (view.lane.enemy_support?.id ?? null),
    });
  }
</script>

{#snippet slot(label: string, champion: Champ | null)}
  <li>
    {#key champion?.id}
      <span {@attach appear}><Picture image={champion?.image ?? ""} name={champion?.name ?? "?"} size="portrait" /></span>
    {/key}
    <span class="caption">{label}</span>
    <span class="name">{champion?.name ?? "Not yet"}</span>
  </li>
{/snippet}

<section class="lane panel" aria-label="Bot lane">
  <ul class="side">
    {#each mine as [label, champion] (label)}{@render slot(label, champion)}{/each}
  </ul>
  <span class="versus">against</span>
  <ul class="side">
    {#each theirs as [label, champion] (label)}{@render slot(label, champion)}{/each}
  </ul>
  {#if view.lane.note}
    <p class="note">{view.lane.note} <span class="caption">Reasoning, not statistics.</span></p>
  {/if}
  {#if view.lane.enemies.length}
    <div class="row fix">
      <span class="caption">{view.lane.guessed ? "Enemy lane is a guess. Change it:" : "Change the enemy lane:"}</span>
      {#each [["adc", "Their ADC", view.lane.enemy_adc], ["support", "Their support", view.lane.enemy_support]] as const as [role, label, current] (role)}
        <select aria-label={label} value={String(current?.id ?? "")} onchange={(e) => correct(role, e.currentTarget.value)}>
          <option value="" disabled>{label}</option>
          {#each view.lane.enemies as enemy (enemy.id)}<option value={String(enemy.id)}>{enemy.name}</option>{/each}
        </select>
      {/each}
    </div>
  {/if}
</section>

<style>
  .lane {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    column-gap: var(--space-3);
    row-gap: var(--space-2);
  }
  .side {
    display: flex;
    gap: var(--space-2);
  }
  li {
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 96px;
    text-align: center;
  }
  .name {
    font: var(--type-body-large);
    min-height: var(--space-3);
  }
  .note {
    flex-basis: 100%;
    order: 1;
  }
  .versus {
    color: var(--muted);
    font: var(--type-heading);
    width: 80px;
    text-align: center;
  }
  /* Its own block, so the selects start on the grid: below, or at the right when wide. */
  .fix {
    width: 312px;
    max-width: 100%;
  }
  .fix .caption {
    flex-basis: 100%;
  }
  /* Narrow: the word sits between the two pairs, under them and over them. */
  @container (max-width: 520px) {
    .versus {
      width: 208px;
      margin-right: calc(100% - 208px);
    }
  }
  @container (min-width: 1104px) {
    .fix {
      margin-left: auto;
    }
  }
  select {
    width: 152px;
  }
</style>
