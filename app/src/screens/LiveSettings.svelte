<script lang="ts">
  import type { Settings, Switches } from "../types";

  let {
    settings,
    hasKey,
    save,
    run,
  }: {
    settings: Settings;
    hasKey: boolean;
    save: (change: Partial<Settings>) => void;
    run: (command: string, args?: Record<string, unknown>) => void;
  } = $props();

  const features: [keyof Switches, string][] = [
    ["items", "Item order and power spikes"],
    ["plan", "Game plan, level warnings and macro reminders"],
    ["watch_out", "Enemy abilities to watch out for"],
    ["fed", "Who is fed"],
    ["recall", "Recall and death tips"],
    ["timers", "Dragon, grubs, herald and baron timers"],
    ["jungle", "Jungle reminders and where they might be"],
    ["strip", "Strip over the game"],
    ["review", "Review after the game (reads the game, shows nothing during it)"],
  ];
</script>

<section class="panel stack" aria-label="Live help">
  <h2>Live help, in a game</h2>
  <p class="warning">
    Riot's developer policy does not approve apps that advise you during a game. Turning these on could get your account
    banned.
  </p>
  <ul>
    {#each features as [key, title] (key)}
      <li>
        <label class="check">
          <input
            type="checkbox"
            checked={settings.live[key]}
            onchange={(e) => save({ live: { ...settings.live, [key]: e.currentTarget.checked } })}
          />
          {title}
        </label>
      </li>
    {/each}
  </ul>
  {#if hasKey && settings.live.plan}
    <p class="caption">With a key, the game plan makes one paid request to Anthropic at the start of each game.</p>
  {/if}
  <div class="row">
    <button onclick={() => run("show_strip", { moving: false })}>Test strip</button>
    <button onclick={() => run("show_strip", { moving: true })}>Move strip</button>
    <button onclick={() => run("lock_strip")}>Lock strip</button>
    <button onclick={() => run("hide_strip")}>Hide strip</button>
  </div>
</section>
