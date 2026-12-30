<script lang="ts">
  import { onWindows } from "../bridge";
  import Helper from "../lib/Helper.svelte";
  import Reviews from "../lib/Reviews.svelte";
  import { appear } from "../motion";
  import type { Snapshot } from "../types";

  let { snapshot, openSettings }: { snapshot: Snapshot; openSettings: () => void } = $props();
  const view = $derived(snapshot.view);
  const noGroups = $derived(!(snapshot.settings.role_groups[snapshot.settings.role] ?? []).some((g) => g.length));
</script>

<div class="stack idle">
  <section class="panel stack" {@attach appear}>
    <h2>{view.message ?? "Waiting for champion select."}</h2>
    {#if noGroups}
      <p>Peel only suggests champions from your own three groups, and you have not chosen any yet.</p>
      <p><button class="primary wide" onclick={openSettings}>Choose your champions</button></p>
    {:else if view.status === "waiting"}
      <p>Picks, runes and advice appear here on their own.</p>
      {#if onWindows}<p>If League is open and this stays, set its location in Settings.</p>{/if}
    {/if}
    {#if !snapshot.has_key}
      <p>Without an Anthropic key, advice comes from statistics and fixed rules. You can add one in Settings.</p>
    {/if}
  </section>
  {#if snapshot.helper}<Helper helper={snapshot.helper} />{/if}
  {#if snapshot.reviews.length}<Reviews reviews={snapshot.reviews} goal={snapshot.goal} />{/if}
</div>

<style>
  .idle {
    max-width: 656px;
  }
</style>
