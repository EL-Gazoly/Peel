<script lang="ts">
  import { send } from "../bridge";
  import type { Settings, Snapshot } from "../types";
  import ChampionList from "./ChampionList.svelte";
  import LiveSettings from "./LiveSettings.svelte";

  let { snapshot }: { snapshot: Snapshot } = $props();
  const settings = $derived(snapshot.settings);
  const groups = $derived([0, 1, 2].map((i) => settings.role_groups[settings.role]?.[i] ?? []));
  let failure = $state("");
  let key = $state("");

  async function run(command: string, args?: Record<string, unknown>) {
    failure = await send(command, args);
  }

  const save = (change: Partial<Settings>) => run("save_settings", { settings: { ...settings, ...change } });

  function saveGroup(index: number, ids: number[]) {
    const next = groups.map((g, i) => (i === index ? ids : g.filter((id) => !ids.includes(id))));
    save({ role_groups: { ...settings.role_groups, [settings.role]: next } });
  }

  async function saveKey() {
    await run("set_key", { key });
    if (!failure) key = "";
  }
</script>

<datalist id="champions">
  {#each snapshot.champions as champion (champion.id)}<option value={champion.name}></option>{/each}
</datalist>

<div class="settings">
  {#if failure}<p class="warning legal" role="alert">{failure}</p>{/if}

  <div class="stack">
  <section class="panel stack" aria-label="Your ADCs">
    <h2>Your ADCs</h2>
    <p>Only these are ever suggested. When it is close, main beats secondary and secondary beats third.</p>
    {#if !snapshot.champions.length}
      <p class="warning">Champion data is still downloading.</p>
    {/if}
    {#each ["Main", "Secondary", "Third"] as title, i (title)}
      <ChampionList {title} ids={groups[i]} champions={snapshot.champions} change={(ids) => saveGroup(i, ids)} />
    {/each}
  </section>

  <section class="panel stack" aria-label="Your support">
    <h2>Your support</h2>
    <label class="tight">
      Riot ID, as name#tag
      <input value={settings.support_riot_id} placeholder="Name#EUW" onchange={(e) => save({ support_riot_id: e.currentTarget.value.trim() })} />
    </label>
    <ChampionList title="Champions they play" ids={settings.support_pool} champions={snapshot.champions} change={(ids) => save({ support_pool: ids })} />
    <p class="caption">The list is used when their profile cannot be read.</p>
  </section>

  <section class="panel stack" aria-label="Runes">
    <h2>Runes and spells</h2>
    <label class="check">
      <input type="checkbox" checked={settings.auto_apply} onchange={(e) => save({ auto_apply: e.currentTarget.checked })} />
      Apply them to League automatically
    </label>
    <div class="row">
      <span class="flash">Flash is on</span>
      {#each [["D", false], ["F", true]] as const as [name, value] (name)}
        <label class="check keys">
          <input type="radio" name="flash" checked={settings.flash_on_f === value} onchange={() => save({ flash_on_f: value })} />
          the {name} key
        </label>
      {/each}
    </div>
  </section>

  </div>
  <div class="stack">
  <LiveSettings {settings} hasKey={snapshot.has_key} {save} {run} />

  <section class="panel stack" aria-label="Claude">
    <h2>Claude</h2>
    <p>{snapshot.has_key ? "A key is saved in your system keychain." : "No key saved. Advice comes from data and rules only."}</p>
    <div class="row">
      <input type="password" bind:value={key} aria-label="Anthropic API key" placeholder="Anthropic API key" autocomplete="off" />
      <button disabled={!key.trim()} onclick={saveKey}>Save key</button>
      {#if snapshot.has_key}<button onclick={() => run("delete_key")}>Remove key</button>{/if}
    </div>
    <p class="caption">Each champion select with a key makes a few paid requests to Anthropic.</p>
    <label class="tight">
      Model
      <select value={settings.ai_model} onchange={(e) => save({ ai_model: e.currentTarget.value })}>
        <option value="claude-sonnet-5-6">Sonnet (better judgement)</option>
        <option value="claude-haiku-5-5">Haiku (faster, cheaper)</option>
      </select>
    </label>
  </section>

  <section class="panel stack" aria-label="Starting">
    <h2>Starting</h2>
    <label class="check">
      <input type="checkbox" checked={settings.open_with_league} onchange={(e) => save({ open_with_league: e.currentTarget.checked })} />
      Open with League
    </label>
    <p class="caption">
      Peel starts when you log in, waits without a window and shows itself at champion select. Closing the window leaves it
      waiting; quit it from its icon in the menu bar or tray.
    </p>
  </section>

  <section class="panel stack" aria-label="Screen">
    <h2>Screen</h2>
    <label class="tight">
      Game screen size, in inches
      <input type="number" min="10" max="100" step="0.1" value={settings.screen_inches} onchange={(e) => save({ screen_inches: Number(e.currentTarget.value) })} />
    </label>
    <label class="tight">
      Game strip width: {Math.round(settings.strip_scale * 100)}%
      <input type="range" min="0.75" max="2" step="0.25" value={settings.strip_scale} onchange={(e) => save({ strip_scale: Number(e.currentTarget.value) })} />
    </label>
    <label class="tight">
      Text size
      <select value={String(settings.text_scale)} onchange={(e) => save({ text_scale: Number(e.currentTarget.value) })}>
        <option value="100">Normal</option>
        <option value="125">Large</option>
        <option value="150">Larger</option>
      </select>
    </label>
    <label class="check">
      <input type="checkbox" checked={settings.animations} onchange={(e) => save({ animations: e.currentTarget.checked })} />
      Animations
    </label>
  </section>

  </div>
  <p class="caption scrim legal">
    Peel isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially
    involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or
    registered trademarks of Riot Games, Inc.
  </p>
</div>

<style>
  .settings {
    display: grid;
    grid-template-columns: minmax(0, 640px);
    align-items: start;
    gap: var(--space-2);
  }
  @container (min-width: 1104px) {
    .settings {
      grid-template-columns: round(down, (100cqw - var(--space-2)) / 2, 8px) minmax(0, 1fr);
    }
    .settings > p {
      grid-column: 1 / -1;
    }
  }
  .flash,
  .keys {
    width: 120px;
  }
  label.tight {
    align-items: flex-start;
  }
  input:not([type="checkbox"], [type="radio"]),
  select {
    width: 240px;
  }
</style>
