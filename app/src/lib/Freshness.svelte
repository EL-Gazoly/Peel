<script lang="ts">
  import { freshness } from "../freshness.js";

  let { patch, games }: { patch: string; games?: number } = $props();
  const label = $derived(freshness(patch, games));
</script>

<!-- A word as well as the colour, so the warning never rests on colour alone. -->
<p class={["caption", { low: label.low }]}>{label.text}{label.low ? " Low data." : ""}</p>

<style>
  .caption.low {
    color: var(--warn);
  }
</style>
