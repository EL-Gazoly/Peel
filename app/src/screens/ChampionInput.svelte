<script lang="ts">
  // A champion box with its own suggestions: WebKit shows none for a <datalist> in this
  // app, and fires nothing on Enter.
  import Picture from "../lib/Picture.svelte";
  import { plain, matching } from "../names.js";
  import type { Champ } from "../types";

  let {
    value = $bindable(""),
    champions,
    label,
    placeholder,
    taken = [],
    pick,
    enter,
  }: {
    value?: string;
    champions: Champ[];
    label: string;
    placeholder: string;
    /** Champions not to suggest. */
    taken?: number[];
    pick: (champion: Champ) => void;
    /** Enter with nothing to suggest; without it the key does what it always does. */
    enter?: (typed: string) => void;
  } = $props();

  let open = $state(false);
  let active = $state(0);
  const uid = $props.id();
  const matches = $derived(open ? matching(champions, value, taken) : []);

  function choose(champion: Champ) {
    open = false;
    pick(champion);
  }

  function key(event: KeyboardEvent) {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      open = true;
      const step = event.key === "ArrowDown" ? 1 : -1;
      active = (active + step + matches.length) % (matches.length || 1);
    } else if (event.key === "Enter" && plain(value)) {
      if (matches[active]) {
        event.preventDefault();
        choose(matches[active]);
      } else enter?.(value);
    } else if (event.key === "Escape") {
      open = false;
    }
  }
</script>

<div class="picker">
  <input
    role="combobox"
    aria-label={label}
    aria-autocomplete="list"
    aria-expanded={matches.length > 0}
    aria-controls="{uid}-list"
    aria-activedescendant={matches[active] ? `${uid}-${matches[active].id}` : undefined}
    {placeholder}
    autocomplete="off"
    autocorrect="off"
    spellcheck="false"
    bind:value
    oninput={() => ((open = true), (active = 0))}
    onkeydown={key}
    onblur={() => (open = false)}
  />
  {#if matches.length}
    <div class="options" id="{uid}-list" role="listbox" aria-label="Champions">
      {#each matches as champion, i (champion.id)}
        <!-- Pressing must not take the focus, or the list closes before the click. -->
        <button
          type="button"
          id="{uid}-{champion.id}"
          role="option"
          aria-selected={i === active}
          tabindex="-1"
          onmousedown={(e) => e.preventDefault()}
          onclick={() => choose(champion)}
        >
          <Picture image={champion.image} name={champion.name} />
          {champion.name}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .picker {
    position: relative;
  }
  input {
    width: 240px;
  }
  /* Over what follows, so that nothing moves while typing. */
  .options {
    position: absolute;
    top: 100%;
    left: 0;
    z-index: 2;
    margin-top: var(--space-half);
    padding: var(--space-half);
    background: var(--panel);
    border-radius: var(--radius-small);
    box-shadow: 0 0 0 1px var(--line);
  }
  .options button {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    width: 232px;
    padding: 0 var(--space-1);
    box-shadow: none;
    text-align: left;
  }
  .options button[aria-selected="true"] {
    background: var(--card-active);
  }
</style>
