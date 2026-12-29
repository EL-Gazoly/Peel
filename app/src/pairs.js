// The two colours of each champion, as OKLCH hues: [main, second]. Main is the name,
// verdict, your slot, headings and Apply; second is runes, skill keys and the end of the
// Apply gradient. The first seven are from the design; the rest are picked by hand from
// the champion's own look. Change any pair here: tokens.test.js checks every one.
export const DEFAULT_PAIR = [305, 230];

export const PAIRS = {
  // From the design's table.
  Aphelios: [262, 215],
  Varus: [305, 355],
  Jhin: [305, 80],
  "Kai'Sa": [325, 285],
  Ezreal: [90, 240],
  Jinx: [355, 230],
  Caitlyn: [295, 85],
  // Hand-picked.
  Ashe: [240, 205], // frost blue, ice
  Corki: [60, 225], // orange flyer, sky
  Draven: [30, 75], // red, axe gold
  Kalista: [180, 160], // spectral teal and green
  "Kog'Maw": [130, 330], // acid green, void pink
  Lucian: [225, 85], // relic light, gold
  "Miss Fortune": [30, 80], // red hair, gold
  Nilah: [200, 90], // water, gold
  Samira: [20, 195], // red, teal
  Senna: [170, 300], // mist teal, shadow violet
  Seraphine: [345, 210], // stage pink, cyan
  Sivir: [85, 190], // gold, turquoise
  Smolder: [40, 300], // ember, dusk
  Tristana: [55, 300], // cannon fire, violet
  Twitch: [135, 100], // venom green, sickly yellow
  Vayne: [15, 275], // crimson, night violet
  Xayah: [340, 30], // magenta plumage, red
  Yunara: [350, 80], // blossom, gold
  Zeri: [125, 95], // electric green, yellow
  Ziggs: [70, 35], // fuse, blast
};

export const pairFor = (name) => PAIRS[name] ?? DEFAULT_PAIR;

/**
 * The picture a champion's colours are read from: the skin worn, or the usual art of a
 * champion with no pair picked. Null leaves the picked pair.
 */
export const pictureFor = (champion, art) =>
  art ?? (champion && !PAIRS[champion.name] ? champion.image.replace("champion/", "splash/") : null);

/** The custom properties tokens.css builds the colours from. `skin` is read from its art. */
export const hues = (name, skin) => {
  const [main, second] = skin ?? pairFor(name);
  return `--hue: ${main}; --hue2: ${second}` + (skin ? `; --tint: ${main}` : "");
};
