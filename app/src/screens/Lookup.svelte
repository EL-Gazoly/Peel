<script lang="ts">
  // Any champion and lane matchup, in a game or not.
  import { send } from "../bridge";
  import Freshness from "../lib/Freshness.svelte";
  import Picture from "../lib/Picture.svelte";
  import { plain, ROLES } from "../names.js";
  import type { Lookup, Matchup, Snapshot } from "../types";
  import ChampionInput from "./ChampionInput.svelte";

  let { snapshot }: { snapshot: Snapshot } = $props();
  const found = $derived(snapshot.lookup);
  const nameOf = (id: number | null | undefined) => snapshot.champions.find((c) => c.id === id)?.name ?? "";
  // What was last looked up stays in the boxes.
  let champion = $derived(snapshot.lookup?.champion.name ?? "");
  let adc = $derived(nameOf(snapshot.lookup?.enemy_adc));
  let support = $derived(nameOf(snapshot.lookup?.enemy_support));
  let failure = $state("");
  // Outside the bot lane there is one opponent, sent in the first box.
  const usual = $derived(snapshot.settings.role);
  const duo = $derived(usual === "adc" || usual === "support");
  const label = (role: string) => {
    const name = ROLES.find((r) => r[0] === role)?.[1] ?? role;
    return role === "adc" ? name : name.toLowerCase();
  };
  const theirs = $derived(duo ? "Their ADC" : usual === "jungle" ? "Their jungler" : `Their ${label(usual)}`);

  async function lookUp(event: SubmitEvent) {
    event.preventDefault();
    const wrong: string[] = [];
    const id = (typed: string) => {
      const name = plain(typed);
      if (!name) return null;
      const match = snapshot.champions.find((c) => plain(c.name) === name);
      if (!match) wrong.push(typed.trim());
      return match?.id ?? null;
    };
    const request = { champion: id(champion), enemy_adc: id(adc), enemy_support: duo ? id(support) : null };
    if (wrong.length) failure = `No champion is called "${wrong[0]}".`;
    else if (!request.champion) failure = "Choose a champion to look up.";
    else failure = await send("look_up", { request });
  }

  const sections: [keyof Pick<Lookup, "best" | "worst">, string][] = [
    ["best", "Goes well against"],
    ["worst", "Goes badly against"],
  ];
</script>

{#snippet matchups(list: Matchup[])}
  <ul class="tight">
    {#each list as entry (entry.champion.id)}
      <li class="entry">
        <Picture image={entry.champion.image} name={entry.champion.name} size="face" round />
        <p>{entry.champion.name}: wins {Math.round(entry.win_rate)}% of {entry.games.toLocaleString("en-US")} games</p>
      </li>
    {/each}
  </ul>
{/snippet}

<div class="stack">
  <section class="panel stack" aria-label="Look up a matchup">
    <h2>Look up a matchup</h2>
    <form class="row" onsubmit={lookUp}>
      <ChampionInput bind:value={champion} champions={snapshot.champions} label="Champion" placeholder="Champion" pick={(c) => (champion = c.name)} />
      <ChampionInput bind:value={adc} champions={snapshot.champions} label={theirs} placeholder={theirs} pick={(c) => (adc = c.name)} />
      {#if duo}
        <ChampionInput bind:value={support} champions={snapshot.champions} label="Their support" placeholder="Their support" pick={(c) => (support = c.name)} />
      {/if}
      <button class="primary" type="submit" disabled={!snapshot.champions.length}>Look up</button>
    </form>
    {#if !snapshot.champions.length}<p class="warning">Champion data is still downloading.</p>{/if}
    {#if failure}<p class="warning" role="alert">{failure}</p>{/if}
  </section>

  {#if found}
    <div class="columns">
      <section class="panel stack" aria-label="The matchup">
        <div class="entry">
          <Picture image={found.champion.image} name={found.champion.name} size="large" round />
          <div>
            <h2 class="name">{found.champion.name}</h2>
            <p class="caption">As {label(found.position)}.</p>
          </div>
        </div>
        {#if found.loading}<p>Looking up.</p>{/if}
        {#if found.matchup}
          <h3>Wins {Math.round(found.matchup.win_rate)}% against {found.matchup.champion.name}</h3>
          <Freshness patch={found.patch} games={found.matchup.games} />
        {/if}
        {#each found.notes as note (note)}<p class="warning">{note}</p>{/each}
        {#if found.advice.length}
          <ul class="tight">
            {#each found.advice as line (line)}<li>{line}</li>{/each}
          </ul>
          <p class="caption">From what these champions do.</p>
        {/if}
        {#if found.can_explain}
          <p><button class="wide" onclick={async () => (failure = await send("explain"))}>Ask Claude to explain</button></p>
          <p class="caption">One paid request to Anthropic.</p>
        {/if}
        {#if found.explaining}<p role="status">Asking Claude.</p>{/if}
        {#if found.error}<p class="warning" role="alert">{found.error}.</p>{/if}
        {#if found.explanation.length}
          <ul class="tight" aria-label="Claude's explanation">
            {#each found.explanation as line (line)}<li>{line}</li>{/each}
          </ul>
          <p class="caption">Claude's explanation.</p>
        {/if}
      </section>

      <div class="stack">
        {#if found.runes.length}
          <section class="panel stack" aria-label="Runes and spells">
            <h2>Runes and spells</h2>
            <ul class="tight">
              {#each [...found.runes, ...found.spells] as icon, i (i)}
                <li class="entry">
                  <Picture image={icon.image} name={icon.name} />
                  <p>{icon.name}</p>
                </li>
              {/each}
            </ul>
            <p class="caption">The most played page.</p>
            <Freshness patch={found.patch} games={found.rune_games} />
          </section>
        {/if}
      </div>

      <div class="stack">
        {#if found.items.length}
          <section class="panel stack" aria-label="Items">
            <h2>Items</h2>
            <ul class="tight">
              {#each found.items as item (item.id)}
                <li class="entry">
                  <Picture image={item.image} name={item.name} />
                  <p>{item.name}</p>
                </li>
              {/each}
            </ul>
            <p class="caption">The most played core, then boots.</p>
            <Freshness patch={found.patch} games={found.item_games} />
          </section>
        {/if}
        {#if found.best.length || found.worst.length}
          <section class="panel stack" aria-label="Other matchups">
            <h2>Other matchups</h2>
            {#each sections as [key, title] (key)}
              {#if found[key].length}
                <h3>{title}</h3>
                {@render matchups(found[key])}
              {/if}
            {/each}
            <Freshness patch={found.patch} />
          </section>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  :global(.app) .name {
    font: var(--type-display);
  }
  /* Top-aligned, with 4 above the text: centring 20 in 32 would leave the grid. */
  .entry {
    display: flex;
    align-items: flex-start;
    gap: var(--space-1);
  }
  .entry > p {
    padding-top: var(--space-half);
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
