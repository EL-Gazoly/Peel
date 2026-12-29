<script lang="ts">
  // What their team deals, and who is in your lane (the client usually does not say).
  import { send } from "../bridge";
  import { freshness } from "../freshness.js";
  import { correction } from "../matchup.js";
  import { ROLES } from "../names.js";
  import type { View } from "../types";

  let { view }: { view: View } = $props();
  const damage = $derived(view.damage);
  const parts = $derived(
    damage
      ? (
          [
            ["physical", damage.physical],
            ["magic", damage.magic],
            ["mixed", damage.mixed],
          ] as const
        ).filter(([, count]) => count > 0)
      : [],
  );
  // Three of five is the most of a team.
  const headline = $derived(
    !damage ? null : damage.physical >= 3 ? "Mostly physical damage" : damage.magic >= 3 ? "Mostly magic damage" : null,
  );

  function correct(role: "adc" | "support" | "solo", id: string) {
    send("set_lane", correction(role, Number(id), view.lane));
  }
  const label = $derived(ROLES.find((r) => r[0] === view.role)?.[1] ?? "");
  const roles = $derived(
    view.role === "adc" || view.role === "support"
      ? ([
          ["adc", "Their ADC", view.lane.enemy_adc],
          ["support", "Their support", view.lane.enemy_support],
        ] as const)
      : ([["solo", view.role === "jungle" ? "Their jungler" : `Their ${label.toLowerCase()}`, view.lane.opponent]] as const),
  );
</script>

<section class="panel info" aria-label="Their team">
  <h2>Their team</h2>
  {#if damage}
    {#if headline}<p>{headline}</p>{/if}
    <ul class="split" aria-label="Damage">
      {#each parts as [kind, count] (kind)}
        <li class={kind} style:flex-grow={count}>{count} {kind}</li>
      {/each}
    </ul>
  {/if}
  {#if view.lane.enemies.length}
    <div class="fix">
      {const what = $derived(view.role === "jungle" ? "their jungler" : "your lane")}
      <p class="caption">{view.lane.guessed ? `${what[0].toUpperCase()}${what.slice(1)} is a guess. Change it:` : `Change ${what}:`}</p>
      {#each roles as [role, label, current] (role)}
        <select aria-label={label} value={String(current?.id ?? "")} onchange={(e) => correct(role, e.currentTarget.value)}>
          <option value="" disabled>{label}</option>
          {#each view.lane.enemies as enemy (enemy.id)}<option value={String(enemy.id)}>{enemy.name}</option>{/each}
        </select>
      {/each}
    </div>
  {:else}
    <p class="muted">Nobody shown yet.</p>
  {/if}
  <div class="fresh tight">
    {#if view.notices.length}
      <ul class="tight" role="status">
        {#each view.notices as notice (notice)}<li class="warning">{notice}</li>{/each}
      </ul>
    {/if}
    <p class="caption">{freshness(view.patch).text}</p>
  </div>
</section>

<style>
  .info {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .split {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-half);
  }
  .split li {
    flex-basis: 64px;
    padding: var(--space-half) var(--space-1);
    border-radius: var(--space-half);
    text-align: center;
  }
  .physical {
    background: var(--physical);
  }
  .magic {
    background: var(--magic);
  }
  .mixed {
    background: var(--mixed);
  }
  .fix {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .fresh {
    margin-top: auto;
  }
</style>
