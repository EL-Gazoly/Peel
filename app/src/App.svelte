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
  <div class="actions">
    <button onclick={() => run("show_strip")}>Show strip</button>
    <button onclick={() => run("hide_strip")}>Hide strip</button>
  </div>
  {#if error}<p role="alert">Could not change the strip: {error}</p>{/if}
</main>

<style>
  :global(body) {
    margin: 0;
  }
  /* Colours sit on `main`: both windows share one stylesheet and the strip's body is clear. */
  main {
    box-sizing: border-box;
    min-height: 100vh;
    padding: var(--space-3);
    background: var(--bg);
    color: var(--text);
    font: var(--type-body);
  }
  h1 {
    margin: 0 0 var(--space-1);
    font: var(--type-title);
  }
  p {
    margin: 0 0 var(--space-2);
    /* Room for two lines, so the buttons stay on the grid whether or not it wraps. */
    min-height: var(--space-5);
  }
  .actions {
    display: flex;
    gap: var(--space-1);
  }
  button {
    font: var(--type-body);
    box-sizing: border-box;
    width: var(--button-width);
    height: var(--space-5);
    padding: 0;
    background: var(--surface);
    color: inherit;
    border: 1px solid var(--border);
    border-radius: var(--space-half);
    cursor: pointer;
  }
  button:hover {
    background: var(--surface-active);
  }
  button:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
  [role="alert"] {
    margin-top: var(--space-2);
    color: var(--danger);
  }
</style>
