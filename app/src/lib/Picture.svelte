<script lang="ts">
  // An image from the cache; the name's first letters if there is none yet.
  import { imageUrl } from "../bridge";

  type Size = "large" | "portrait" | "face" | "icon";
  let { image, name, size = "icon", round = false }: { image: string; name: string; size?: Size; round?: boolean } = $props();
  let failed = $state("");
  const missing = $derived(!image || failed === image);
</script>

<span class={["picture", size, { round }]} title={name}>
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
    border-radius: var(--radius-small);
    background: var(--card-active);
    color: var(--muted);
    font: var(--type-caption);
    overflow: hidden;
  }
  .face {
    width: var(--face);
    height: var(--face);
  }
  .portrait {
    width: var(--portrait);
    height: var(--portrait);
  }
  .large {
    width: var(--portrait-large);
    height: var(--portrait-large);
  }
  .round {
    border-radius: 50%;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
</style>
