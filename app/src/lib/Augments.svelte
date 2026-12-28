<script lang="ts">
  // For reference: the game does not say which three are on offer.
  import type { Augment } from "../types";

  let { augments, champion }: { augments: Augment[]; champion: string } = $props();
</script>

<section class="panel" aria-label="Augments for {champion}">
  <h2>Popular augments</h2>
  <p class="muted caption">Often taken on {champion}. Riot does not allow win rates for them.</p>
  <ul>
    {#each augments as augment (augment.name)}
      <li>
        <h3>{augment.name}</h3>
        {#if augment.text}<p>{augment.text}</p>{/if}
      </li>
    {/each}
  </ul>
</section>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin-top: var(--space-2);
  }
  h3 {
    color: var(--accent);
  }
</style>
