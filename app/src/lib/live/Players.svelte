<script lang="ts">
  import type { Live } from "../../types";
  import Picture from "../Picture.svelte";

  let { players }: { players: Live["players"] } = $props();
</script>

<section class="panel stack" aria-label="Fed players">
  <h2>Fed players</h2>
  <ul class="stack">
    {#each players as player (player.champion.name + player.enemy)}
      <li class="player">
        <Picture image={player.champion.image} name={player.champion.name} size="portrait" round />
        <div>
          <h3>{player.champion.name} {player.score}</h3>
          <p>{player.enemy ? "Enemy." : "Your team."} {player.note}</p>
        </div>
      </li>
    {/each}
  </ul>
</section>

<style>
  .player {
    display: flex;
    gap: var(--space-2);
  }
</style>
