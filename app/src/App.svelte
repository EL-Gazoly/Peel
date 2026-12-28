<script lang="ts">
  import { onMount } from "svelte";
  import { subscribe } from "./bridge";
  import { setMotion } from "./motion";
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

  $effect(() => setMotion(snapshot?.settings.animations ?? true));

  onMount(() => {
    subscribe((next) => (snapshot = next));
  });
</script>

<main class="app" style:zoom={(snapshot?.settings.text_scale ?? 100) / 100}>
  <div class="page stack">
    <header>
      <h1>Peel</h1>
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
      {#if snapshot.view.notices.length}
        <ul class="tight" role="status">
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
</style>
