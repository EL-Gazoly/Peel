<script lang="ts">
  // The page as League lays it out: both trees whole, what to take lit.
  import { send } from "../bridge";
  import { freshness } from "../freshness.js";
  import type { Icon, Snapshot } from "../types";
  import Picture from "./Picture.svelte";

  let { snapshot }: { snapshot: Snapshot } = $props();
  const runes = $derived(snapshot.view.runes);
  const trees = $derived(
    runes
      ? [
          { tree: runes.primary_tree, rows: runes.primary_rows, picked: runes.primary, main: true },
          { tree: runes.secondary_tree, rows: runes.secondary_rows, picked: runes.secondary, main: false },
        ]
      : [],
  );
  const changed = $derived(
    runes ? [...runes.primary, ...runes.secondary, ...runes.shards, ...runes.spells].filter((i) => i.changed) : [],
  );
  const fresh = $derived(freshness(snapshot.view.patch, runes?.games));
  let failure = $state("");

  async function run(command: string, args?: Record<string, unknown>) {
    failure = await send(command, args);
  }
  const taken = (picked: Icon[], icon: Icon) => picked.some((p) => p.id === icon.id);
</script>

{#if runes}
  <section class="panel page" aria-label="Runes and spells">
    <div class="trees">
      {#each trees as { tree, rows, picked, main } (main)}
        <div class={["tree", { main }]}>
          <h3>{tree.name}</h3>
          {#each rows as row, i (i)}
            <ul class={["runes", { keys: main && i === 0 }]}>
              {#each row as icon (icon.id)}
                {const on = $derived(taken(picked, icon))}
                <li class={["rune", { on, changed: on && icon.changed }]} aria-label="{icon.name}{on ? ', take' : ''}">
                  <Picture image={icon.image} name={icon.name} size={main && i === 0 ? "portrait" : "face"} round />
                </li>
              {/each}
            </ul>
          {/each}
        </div>
      {/each}
    </div>
    <div class="side">
      <ul class="spells" aria-label="Summoner spells">
        {#each runes.spells as icon, i (icon.id)}
          <li class={["spell", { changed: icon.changed }]}>
            <Picture image={icon.image} name={icon.name} size="face" />
            <p class="caption">{icon.name} on {i === 0 ? "D" : "F"}</p>
          </li>
        {/each}
      </ul>
      <ul class="shards" aria-label="Stat shards">
        {#each runes.shards as icon, i (i)}
          <li class={["rune on", { changed: icon.changed }]} aria-label={icon.name}>
            <Picture image={icon.image} name={icon.name} round />
          </li>
        {/each}
      </ul>
      <button class="primary" disabled={runes.applying} onclick={() => run("apply_now")}>
        {runes.applying ? "Applying" : "Apply"}
      </button>
      <label class="check">
        <input
          type="checkbox"
          checked={snapshot.settings.auto_apply}
          onchange={(e) => run("save_settings", { settings: { ...snapshot.settings, auto_apply: e.currentTarget.checked } })}
        />
        Auto-apply
      </label>
    </div>
    {#if runes.candidates.length}
      <div class="notes">
        <h3>How the pages compare. Pick one to switch.</h3>
        <ul class="pages">
          {#each runes.candidates as page (page.label)}
            <li class={["candidate", { here: page.here }]}>
              <button
                aria-pressed={page.here}
                disabled={runes.applying}
                onclick={() => run("choose_runes", { label: page.label })}
              >
              <Picture image={page.keystone.image} name={page.keystone.name} size="face" round />
              <div>
                <p class="label">{page.label}{page.here ? " (on screen)" : ""}</p>
                <p>
                  {page.keystone.name} and {page.secondary_tree.name}{page.other.length ? `, with ${page.other.join(", ")}` : ""}
                </p>
                <p class="caption">{page.numbers}</p>
              </div>
              </button>
            </li>
          {/each}
        </ul>
      </div>
    {/if}
    <div class="notes" role="status">
      {#if runes.applied}<p>Applied to League.</p>{/if}
      {#if runes.error}<p class="error">{runes.error}</p>{/if}
      {#if failure}<p class="error">{failure}</p>{/if}
      {#if snapshot.pages_needed.length}
        <p>Peel will keep using the page you choose, and overwrite what is on it.</p>
        <div class="row">
          {#each snapshot.pages_needed as page (page.id)}
            <button class="wide" onclick={() => run("choose_page", { id: page.id })}>Use "{page.name}"</button>
          {/each}
        </div>
      {/if}
      {#if changed.length}<p>Changed for this game, glowing white: {changed.map((i) => i.name).join(", ")}.</p>{/if}
      {#if runes.reason}<p>{runes.reason}</p>{/if}
      {#if runes.spell_note}<p>{runes.spell_note}</p>{/if}
      <p class={["caption", { low: fresh.low }]}>
        {runes.source === "chosen" ? "Your pick" : runes.source === "ai" ? "Claude's page" : runes.source === "matchup" ? "Matchup page" : "Most played page"} for {runes.champion.name}{runes.frozen || runes.source === "chosen"
          ? ""
          : ", may still change"}. {fresh.text}{fresh.low ? " Low data." : ""}
      </p>
    </div>
  </section>
{/if}

<style>
  .page {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: flex-start;
    column-gap: var(--space-3);
    row-gap: var(--space-1);
    padding-block: var(--space-1);
  }
  .trees {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-5);
  }
  .tree {
    display: flex;
    flex-direction: column;
    gap: var(--space-half);
    width: 168px;
  }
  .tree.main {
    width: 240px;
  }
  .tree h3 {
    color: var(--accent);
  }
  .runes {
    display: flex;
    justify-content: space-between;
  }
  .rune {
    border-radius: 50%;
  }
  .runes .rune:not(.on) {
    filter: grayscale(1);
    opacity: 0.35;
  }
  .rune.on {
    box-shadow:
      0 0 0 2px var(--accent2),
      0 0 12px var(--accent2);
  }
  .rune.changed {
    box-shadow:
      0 0 0 2px var(--glow),
      0 0 16px 4px var(--glow);
  }
  .side {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-1);
    width: 184px;
  }
  .side button {
    width: 100%;
  }
  .spells,
  .shards {
    display: flex;
    gap: var(--space-2);
  }
  .spell {
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 80px;
    gap: var(--space-half);
    text-align: center;
  }
  .spell :global(.picture) {
    box-shadow: 0 0 0 2px var(--accent);
  }
  .spell.changed :global(.picture) {
    box-shadow:
      0 0 0 2px var(--glow),
      0 0 16px 4px var(--glow);
  }
  .notes {
    flex-basis: 100%;
  }
  .notes h3 {
    color: var(--accent);
    margin-bottom: var(--space-1);
  }
  .pages {
    display: grid;
    grid-template-columns: repeat(auto-fill, min(100%, 272px));
    gap: var(--space-1) var(--space-3);
  }
  .candidate button {
    display: flex;
    align-items: flex-start;
    gap: var(--space-1);
    width: 100%;
    height: 100%;
    padding: var(--space-1);
    text-align: left;
    font: var(--type-body);
  }
  .candidate.here button {
    box-shadow: inset 0 0 0 2px var(--accent2);
  }
  .here :global(.picture) {
    box-shadow: 0 0 0 2px var(--accent2);
  }
  .here .label {
    font: var(--type-strong);
  }
  .error {
    color: var(--danger);
  }
  :global(.app) .caption.low {
    color: var(--warn);
  }
</style>
