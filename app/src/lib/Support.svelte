<script lang="ts">
  import type { View } from "../types";
  import Cards from "./Cards.svelte";

  let { view }: { view: View } = $props();
  const support = $derived(view.support);
</script>

{#if support.suggestions.length}
  <Cards title="Tell your support" cards={support.suggestions} support />
{:else if support.message}
  <section class="panel" aria-label="Tell your support"><p>{support.message}</p></section>
{/if}
