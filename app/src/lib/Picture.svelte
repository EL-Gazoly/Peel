<script lang="ts">
  // An image from the cache; the name's first letters if there is none yet.
  import { imageUrl } from "../bridge";

  let { image, name, size = "icon" }: { image: string; name: string; size?: "large" | "portrait" | "icon" } = $props();
  let failed = $state("");
  const missing = $derived(!image || failed === image);
</script>

<span class="picture {size}" title={name}>
  {#if missing}
    <span aria-hidden="true">{name.slice(0, 2)}</span>
  {:else}
    <img src={imageUrl(image)} alt="" onerror={() => (failed = image)} />
  {/if}
</span>

<style>
  .picture {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: center;
    width: var(--icon);
    height: var(--icon);
    border-radius: var(--space-half);
    background: var(--surface-active);
    color: var(--muted);
    font: var(--type-caption);
    overflow: hidden;
  }
  .portrait {
    width: var(--portrait);
    height: var(--portrait);
  }
  .large {
    width: var(--portrait-large);
    height: var(--portrait-large);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
</style>
