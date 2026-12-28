<script lang="ts">
  import { send } from "../bridge";
  import type { Helper } from "../types";
  import Freshness from "./Freshness.svelte";
  import Picture from "./Picture.svelte";

  let { helper }: { helper: Helper } = $props();
  let failure = $state("");
  const rate = (value: number) => `${Math.round(value)}%`;

  async function answer(choice: "up" | "down" | "keep") {
    failure = await send("answer_helper", { up: helper.up.id, down: helper.down.id, choice });
  }
</script>

<section class="panel stack" aria-label="Group helper">
  <h2>Group helper</h2>
  <div class="row">
    <Picture image={helper.up.image} name={helper.up.name} size="large" round />
    <Picture image={helper.down.image} name={helper.down.name} size="large" round />
  </div>
  <p>
    You win {rate(helper.up_rate)} of {helper.up_games} games on {helper.up.name} ({helper.up_group} group), against {rate(
      helper.down_rate,
    )} of {helper.down_games} on {helper.down.name} ({helper.down_group} group).
  </p>
  <div class="row">
    <button class="primary wide" onclick={() => answer("up")}>Move {helper.up.name} up</button>
    <button class="wide" onclick={() => answer("down")}>Move {helper.down.name} down</button>
    <button onclick={() => answer("keep")}>Keep both</button>
  </div>
  {#if failure}<p class="warning" role="alert">{failure}</p>{/if}
  <p class="caption">From your ranked games this season. Nothing changes unless you choose.</p>
  <Freshness patch={helper.patch} />
</section>
