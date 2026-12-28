<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  let error = $state("");

  async function run(command: "show_strip" | "hide_strip") {
    error = "";
    try {
      await invoke(command);
    } catch (e) {
      error = String(e);
    }
  }
</script>

<main>
  <h1>Peel</h1>
  <p>Stage 1 test build: check that the game strip shows over League.</p>
  <button onclick={() => run("show_strip")}>Show strip</button>
  <button onclick={() => run("hide_strip")}>Hide strip</button>
  {#if error}<p role="alert">{error}</p>{/if}
</main>

<style>
  /* Colours sit on `main`: both windows share one stylesheet and the strip's body is clear. */
  main {
    box-sizing: border-box;
    min-height: 100vh;
    padding: 1.5rem;
    background: #0b121c;
    color: #e8dfc8;
    font-family: system-ui, sans-serif;
  }
  button {
    font: inherit;
    padding: 0.5rem 1rem;
    margin-right: 0.5rem;
    background: #16263a;
    color: inherit;
    border: 1px solid #c8a050;
    border-radius: 4px;
    cursor: pointer;
  }
</style>
