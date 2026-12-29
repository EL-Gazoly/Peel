// The colours of the picture on screen, once Rust has read them.
import { skinHues } from "./bridge";

export function skinPair(picture: () => string | null): { readonly pair: [number, number] | null } {
  const wanted = $derived(picture());
  let read = $state<{ picture: string; pair: [number, number] | null } | null>(null);
  $effect(() => {
    const asked = wanted;
    if (asked) skinHues(asked).then((pair) => (read = { picture: asked, pair }));
  });
  return {
    get pair() {
      // A late answer for the last picture is not this one's.
      return read && read.picture === wanted ? read.pair : null;
    },
  };
}
