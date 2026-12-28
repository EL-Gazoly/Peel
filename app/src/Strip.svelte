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
    background: rgb(11 18 28 / 0.82);
    border: 1px solid #c8a050;
    border-radius: 8px;
    color: #f2ead6;
    font: 600 15px/1.45 system-ui, sans-serif;
  }
  p {
    margin: 0;
    white-space: nowrap;
  }
</style>
