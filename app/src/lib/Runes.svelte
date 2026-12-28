<script lang="ts">
  import { send } from "../bridge";
  import { appear } from "../motion";
  import type { Icon, Snapshot } from "../types";
  import Picture from "./Picture.svelte";
  import Freshness from "./Freshness.svelte";

  let { snapshot }: { snapshot: Snapshot } = $props();
  const runes = $derived(snapshot.view.runes);
  let failure = $state("");

  async function run(command: string, args?: Record<string, unknown>) {
    failure = await send(command, args);
  }
</script>

{#snippet line(icon: Icon, size: "portrait" | "icon", key = "")}
  <li class={{ changed: icon.changed }}>
    <Picture image={icon.image} name={icon.name} {size} />
    <span class="name">{icon.name}</span>
    {#if key}<span class="caption">on {key}</span>{/if}
    {#if icon.changed}<span class="mark" role="img" aria-label="changed">◆</span>{/if}
  </li>
{/snippet}

<section class="panel stack" aria-label="Runes and spells">
  <h2>Runes and spells</h2>
  {#if !runes}
    <p>They appear once your champion is showing.</p>
  {:else}
    <p class="caption">
      For {runes.champion.name}. {runes.source === "ai" ? "Claude's page" : "Most played page"}{runes.frozen ? "" : ", may still change"}.
    </p>
    <Freshness patch={snapshot.view.patch} games={runes.games} />
    <!-- The action comes first: it is what there is little time for. -->
    <div class="row">
      <button class="primary" disabled={runes.applying} onclick={() => run("apply_now")}>
        {runes.applying ? "Applying" : "Apply all"}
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
    <div class="tight" role="status">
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
    </div>
    {#key `${runes.champion.id}-${runes.source}`}
      <div class="stack" {@attach appear}>
        <div class="trees">
          <div class="tree tight">
            <h3>{runes.primary_tree.name}</h3>
            <ul>
              {#each runes.primary as icon, i (icon.id)}{@render line(icon, i === 0 ? "portrait" : "icon")}{/each}
            </ul>
          </div>
          <div class="tree tight">
            <h3>{runes.secondary_tree.name}</h3>
            <ul>
              {#each runes.secondary as icon (icon.id)}{@render line(icon, "icon")}{/each}
            </ul>
            <ul aria-label="Stat shards">
              {#each runes.shards as icon, i (i)}{@render line(icon, "icon")}{/each}
            </ul>
          </div>
        </div>
        <ul class="trees" aria-label="Summoner spells">
          {#each runes.spells as icon, i (icon.id)}{@render line(icon, "icon", i === 0 ? "D" : "F")}{/each}
        </ul>
      </div>
    {/key}
    {#if [...runes.primary, ...runes.secondary, ...runes.shards, ...runes.spells].some((i) => i.changed)}
      <p class="caption">◆ changed from the most played page for this game.</p>
    {/if}
    {#if runes.reason}<p>{runes.reason}</p>{/if}
  {/if}
</section>

<style>
  .trees {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--space-1) var(--space-2);
  }
  .tree,
  .trees > li {
    width: 200px;
  }
  .tree ul + ul {
    margin-top: var(--space-1);
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-half) var(--space-1);
    border-radius: var(--space-half);
  }
  .changed {
    background: var(--surface-active);
  }
  .name {
    font: var(--type-body-large);
  }
  .mark {
    margin-left: auto;
    font: var(--type-caption);
    color: var(--warn);
  }
  .error {
    color: var(--danger);
  }
</style>
