<script lang="ts">
  import { onMount } from "svelte";
  import { subscribe } from "./bridge";
  import Backdrop from "./lib/Backdrop.svelte";
  import { setMotion } from "./motion";
  import { hues, pictureFor } from "./pairs.js";
  import { skinPair } from "./skin.svelte";
  import Game from "./screens/Game.svelte";
  import Idle from "./screens/Idle.svelte";
  import Lookup from "./screens/Lookup.svelte";
  import Select from "./screens/Select.svelte";
  import Settings from "./screens/Settings.svelte";
  import type { Snapshot } from "./types";

  let snapshot = $state<Snapshot | null>(null);
  const opened = new URLSearchParams(location.search).get("scene");
  let inSettings = $state(opened === "settings");
  let inLookup = $state(opened === "lookup");

  // Champion select comes first: it has a time limit.
  let status = "";
  $effect(() => {
    const now = snapshot?.view.status ?? "";
    if (now === "select" && status !== "select" && status !== "") inLookup = false;
    status = now;
  });

  // The champion the screen is about gives it its art and its two colours.
  const shown = $derived.by(() => {
    if (!snapshot || inSettings) return null;
    const { view, lookup, reviews, champions } = snapshot;
    if (inLookup) return lookup?.champion ?? null;
    if (view.status === "select") return view.pick.best?.champion ?? null;
    if (view.status === "in_game") return view.live?.champion ?? null;
    return champions.find((c) => c.id === reviews[0]?.champion_id) ?? null;
  });
  const art = $derived.by(() => {
    if (!snapshot || inSettings || inLookup) return null;
    const { view } = snapshot;
    return view.status === "in_game" ? view.live?.art : view.art;
  });
  const skin = skinPair(() => pictureFor(shown, art));
  // On the root, so that the page behind the screens takes the tint too.
  $effect(() => {
    document.documentElement.style.cssText = hues(shown?.name, skin.pair);
  });
  const selecting = $derived(!inSettings && !inLookup && snapshot?.view.status === "select");

  $effect(() => setMotion(snapshot?.settings.animations ?? true));

  onMount(() => {
    subscribe((next) => (snapshot = next));
  });
</script>

<main class="app" style:zoom={(snapshot?.settings.text_scale ?? 100) / 100}>
  <Backdrop champion={shown?.image ?? ""} {art} />
  <div class="page stack">
    <!-- Champion select is all answer: there the buttons sit over the art. -->
    <header class={{ floating: selecting }}>
      <h1 class="scrim">Peel</h1>
      <div class="row">
        <button
          onclick={() => {
            inLookup = inSettings || !inLookup;
            inSettings = false;
          }}>{inLookup && !inSettings ? "Back" : "Look up"}</button
        >
        <button onclick={() => (inSettings = !inSettings)}>{inSettings ? "Done" : "Settings"}</button>
      </div>
    </header>
    {#if snapshot}
      <!-- Champion select shows them in the panel under their team. -->
      {#if snapshot.view.notices.length && !selecting}
        <ul class="tight scrim notices" role="status">
          {#each snapshot.view.notices as notice (notice)}<li class="warning">{notice}</li>{/each}
        </ul>
      {/if}
      {#if inSettings}
        <Settings {snapshot} />
      {:else if inLookup}
        <Lookup {snapshot} />
      {:else if snapshot.view.status === "in_game"}
        <Game {snapshot} openSettings={() => (inSettings = true)} />
      {:else if snapshot.view.status === "select"}
        <Select {snapshot} />
      {:else}
        <Idle {snapshot} openSettings={() => (inSettings = true)} />
      {/if}
    {/if}
  </div>
</main>

<style>
  :global(body) {
    margin: 0;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  header button {
    width: var(--button-width);
  }
  .notices {
    align-self: flex-start;
  }
  @container (min-width: 1104px) {
    header.floating {
      position: absolute;
      top: var(--space-2);
      /* Inside the middle column: past their team and both gaps. */
      right: calc(var(--side) + 2 * var(--space-2));
      z-index: 1;
    }
    header.floating h1 {
      display: none;
    }
  }
</style>
