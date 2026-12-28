<script lang="ts">
  import Build from "../lib/Build.svelte";
  import LanePlan from "../lib/LanePlan.svelte";
  import Pick from "../lib/Pick.svelte";
  import Runes from "../lib/Runes.svelte";
  import Support from "../lib/Support.svelte";
  import Team from "../lib/Team.svelte";
  import TheirTeam from "../lib/TheirTeam.svelte";
  import WatchOut from "../lib/live/WatchOut.svelte";
  import type { Snapshot } from "../types";

  let { snapshot }: { snapshot: Snapshot } = $props();
  const view = $derived(snapshot.view);
  const ask = $derived(view.support.suggestions[0]?.champion ?? null);
</script>

<!-- The answer comes first in the page, so it is first when there is one column. -->
<div class="select">
  <div class="answer">
    <Pick {view} />
    <Support {view} />
    <Runes {snapshot} />
    {#if view.build}<Build build={view.build} />{/if}
    {#if view.watch_out.length}<WatchOut list={view.watch_out.slice(0, 2)} patch={view.patch} compact />{/if}
  </div>
  <div class="ours">
    <Team seats={view.team.mine} label="Your team" {ask} />
    <LanePlan {view} />
  </div>
  <div class="theirs">
    <Team seats={view.team.theirs} label="Their team" enemy />
    <TheirTeam {view} />
  </div>
</div>

<style>
  .select {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-areas: "answer" "ours" "theirs";
    gap: var(--space-2);
  }
  .answer,
  .ours,
  .theirs {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }
  .answer {
    grid-area: answer;
  }
  .ours {
    grid-area: ours;
  }
  .theirs {
    grid-area: theirs;
  }
  /* The panel under each team reaches the foot of the answer. */
  .ours > :global(section),
  .theirs > :global(section) {
    flex: 1;
  }
  @container (min-width: 720px) {
    .select {
      grid-template-columns: round(down, (100cqw - var(--space-2)) / 2, 8px) minmax(0, 1fr);
      grid-template-areas: "answer answer" "ours theirs";
    }
  }
  @container (min-width: 1104px) {
    .select {
      grid-template-columns: var(--side) minmax(0, 1fr) var(--side);
      grid-template-areas: "ours answer theirs";
    }
  }
</style>
