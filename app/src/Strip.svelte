<script lang="ts">
</script>

<!-- Sample text only; live lines arrive in stage 3. -->
<div class="strip">
  <p>Peel strip test: you should see this over the game</p>
  <p>Clicks and keys must go to League, not to this box</p>
  <p>Sample: Dragon in 1:00, push the wave</p>
</div>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
    user-select: none;
  }
  .strip {
    box-sizing: border-box;
    height: 100vh;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    /* Solid, so that contrast holds over any game scene. */
    background: var(--strip-bg);
    /* A shadow, not a border: it takes no space, so the lines stay on the grid. */
    box-shadow: inset 0 0 0 1px var(--border);
    border-radius: var(--space-1);
    color: var(--text);
    font: var(--type-body-large);
    font-variant-numeric: tabular-nums;
  }
  p {
    align-self: stretch;
    margin: 0;
    text-align: center;
    white-space: nowrap;
  }
</style>
