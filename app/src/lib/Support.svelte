<script lang="ts">
  import type { View } from "../types";
  import Cards from "./Cards.svelte";

  let { view }: { view: View } = $props();
  const support = $derived(view.support);
  // Bot lane has a partner to name champions to; the others can only tell the team.
  const title = $derived(
    view.role === "support" ? "Tell your ADC" : view.role === "adc" ? "Tell your support" : "Tell your team",
  );
</script>

{#if support.suggestions.length}
  <Cards {title} cards={support.suggestions} support />
{:else if support.message}
  <section class="panel" aria-label={title}><p>{support.message}</p></section>
{/if}
