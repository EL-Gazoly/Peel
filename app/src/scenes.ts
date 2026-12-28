// Fixed champion selects for tests and screenshots. Not real statistics.
import type { Champ, Helper, Icon, Live, Lookup, Review, Settings, Snapshot, View } from "./types";

const champ = (id: number, name: string, key = name): Champ => ({ id, name, image: `champion/${key}` });
const jinx = champ(222, "Jinx");
const kaisa = champ(145, "Kai'Sa", "Kaisa");
const missFortune = champ(21, "Miss Fortune", "MissFortune");
const ezreal = champ(81, "Ezreal");
const caitlyn = champ(51, "Caitlyn");
const lux = champ(99, "Lux");
const lulu = champ(117, "Lulu");
const thresh = champ(412, "Thresh");
const nautilus = champ(111, "Nautilus");

const rune = (id: number, name: string, changed = false): Icon => ({ id, name, image: `rune/${id}`, changed });
const shard = (id: number, name: string): Icon => ({ id, name, image: `shard/${id}`, changed: false });
const spell = (id: number, name: string, changed = false): Icon => ({ id, name, image: `spell/${id}`, changed });

const settings: Settings = {
  role: "adc",
  role_groups: { adc: [[222, 145], [21], [81]] },
  support_riot_id: "Duo Partner#EUW",
  support_pool: [117, 412, 111],
  screen_inches: 34,
  strip_scale: 1,
  text_scale: 100,
  animations: false,
  auto_apply: true,
  flash_on_f: true,
  ai_model: "claude-sonnet-5-6",
  overwrite_page: null,
  open_with_league: true,
  declined: [],
  live: { strip: false, items: false, plan: false, watch_out: false, fed: false, recall: false, timers: false, jungle: false, review: false },
  strip_at: null,
};

const select: View = {
  status: "select",
  message: null,
  notices: [],
  patch: "16.24.1",
  pick: {
    best: {
      champion: kaisa,
      group: "main",
      reasons: [
        "Her dash and shield give a way out when Lux lands a root, which the other choices lack.",
        "Wins 51% of 12,480 games against Caitlyn.",
        "Caitlyn and Lux can poke this range down.",
      ],
      thin: true,
      games: 12480,
    },
    others: [
      { champion: jinx, group: "main", reasons: ["Wins 52% of 19,241 games against Caitlyn."], thin: true, games: 19241 },
      { champion: missFortune, group: "secondary", reasons: ["Heavy crowd control in lane and little way to dodge it."], thin: true, games: 8011 },
      { champion: ezreal, group: "third", reasons: ["Can get away when Lux goes in."], thin: true, games: 15230 },
    ],
    source: "ai",
    message: null,
    thinking: false,
  },
  support: {
    suggestions: [
      { champion: thresh, group: "", reasons: ["Wins 52% of 9,877 games against Lux.", "Wins 54% with your Jinx."], thin: false, games: 9877 },
      { champion: nautilus, group: "", reasons: ["Can jump on Lux."], thin: true, games: 0 },
      { champion: lulu, group: "", reasons: ["Comfort: 63 games, 49% won."], thin: false, games: 9156 },
    ],
    message: null,
    note: "From your saved support's profile (their name is hidden here).",
  },
  lane: { my_support: null, enemy_adc: caitlyn, enemy_support: lux, guessed: true,
    note: "Expect poke from range: take short trades when their spells are down and do not stand behind minions.",
    enemies: [caitlyn, lux] },
  live: null,
  runes: {
    champion: kaisa,
    primary_tree: rune(8000, "Precision"),
    primary: [rune(8008, "Lethal Tempo"), rune(8009, "Presence of Mind"), rune(9103, "Legend: Bloodline"), rune(8014, "Coup de Grace", true)],
    secondary_tree: rune(8300, "Inspiration"),
    secondary: [rune(8345, "Biscuit Delivery", true), rune(8321, "Cash Back")],
    shards: [shard(5005, "Attack Speed"), shard(5008, "Adaptive Force"), shard(5011, "Health")],
    spells: [spell(7, "Heal", true), spell(4, "Flash")],
    source: "ai",
    reason: "Caitlyn and Lux trade from range, so take Biscuits and Heal to last the lane.",
    games: 42642,
    frozen: true,
    applied: true,
    applying: false,
    error: null,
  },
  games: 12480,
  low_data: true,
};

const champions = [caitlyn, ezreal, jinx, kaisa, lulu, lux, missFortune, nautilus, thresh];

const base: Snapshot = {
  view: select,
  settings,
  champions,
  pages_needed: [],
  has_key: true,
  client_found: true,
  lookup: null,
  helper: null,
  reviews: [],
};

const item = (id: number, name: string) => ({ id, name, image: `item/${id}` });
const step = (id: number, name: string, extra: Partial<NonNullable<Live["items"]>["steps"][number]> = {}) => ({
  item: item(id, name),
  owned: false,
  next: false,
  reason: null,
  alternative: null,
  ...extra,
});

// Every panel at once, with the longest names, to check nothing is clipped.
const live: Live = {
  patch: "16.24.1",
  message: null,
  loading: false,
  items: {
    starter: [item(1055, "Doran's Blade")],
    steps: [
      step(6672, "Kraken Slayer", { owned: true }),
      step(3006, "Berserker's Greaves", { owned: true }),
      step(3085, "Runaan's Hurricane", { next: true }),
      step(3031, "Infinity Edge"),
      step(3033, "Mortal Reminder", { reason: "Aatrox heals a lot: this cuts healing.", alternative: "Lord Dominik's Regards" }),
      step(3026, "Guardian Angel", { reason: "Zed is fed and can reach you." }),
    ],
    next: "Next: Runaan's Hurricane (900)",
    games: 12480,
  },
  plan: {
    lines: [
      "Play safe early (47% of games won against Caitlyn).",
      "Trade just after their poke misses, and keep your health up.",
      "Let the wave come to you and freeze it near your tower.",
      "Level 2 and level 6 are the all-in moments.",
      "Amumu ganks hard: ward before you push past the river.",
    ],
    source: "rules",
    games: 12480,
  },
  watch_out: [
    { champion: lux, key: "Q", ability: "Light Binding", text: "Lux releases a sphere of light that binds and deals damage to up to two enemy units." },
    { champion: caitlyn, key: "W", ability: "Yordle Snap Trap", text: "Caitlyn sets a trap that roots the first enemy champion to step on it." },
  ],
  players: [
    { champion: missFortune, enemy: true, score: "7/1/3", note: "Do not trade with them alone." },
    { champion: kaisa, enemy: false, score: "5/0/2", note: "You are ahead: press it, but do not die." },
  ],
  alerts: [
    { kind: "objective", text: "Dragon at 15:00: push your wave, then move" },
    { kind: "recall", text: "Recall when the wave allows: gold for Runaan's Hurricane" },
  ],
  strip: { next: null, lines: [] },
  notices: [],
};

const idle = (status: View["status"], message: string): View => ({
  ...select,
  status,
  message,
  pick: { best: null, others: [], source: "", message: null, thinking: false },
  runes: null,
});

const against = (champion: Champ, win_rate: number, games: number) => ({ champion, win_rate, games });

const lookup: Lookup = {
  champion: kaisa,
  position: "adc",
  patch: "16.24.1",
  enemy_adc: 51,
  enemy_support: 99,
  loading: false,
  matchup: against(caitlyn, 47.2, 12480),
  best: [against(ezreal, 53.1, 15230), against(jinx, 51.4, 19241)],
  worst: [against(missFortune, 46.2, 8011), against(caitlyn, 47.2, 12480)],
  runes: select.runes ? [...select.runes.primary, ...select.runes.secondary, ...select.runes.shards] : [],
  spells: select.runes?.spells ?? [],
  rune_games: 42642,
  items: [item(6672, "Kraken Slayer"), item(3085, "Runaan's Hurricane"), item(3031, "Infinity Edge"), item(3006, "Berserker's Greaves")],
  item_games: 150,
  advice: live.plan?.lines.slice(0, 4) ?? [],
  notes: ["Statistics have no numbers against a support: that part is reasoning from what the champions do."],
  explanation: [],
  explaining: false,
  can_explain: true,
  error: null,
};

const helper: Helper = {
  patch: "16.24.1",
  up: missFortune,
  up_group: "secondary",
  up_rate: 58.3,
  up_games: 36,
  down: kaisa,
  down_group: "main",
  down_rate: 46.9,
  down_games: 49,
};

const review = (started: number, champion: string, won: boolean | null): Review => ({
  role: "adc",
  champion_id: 222,
  champion,
  started,
  minutes: 31,
  won,
  kills: 7,
  deaths: 9,
  assists: 11,
  creeps: 214,
  followed: ["Pick: Peel's suggestion.", "Runes: Peel's page was applied.", "Items: 3 of the first 4 on the list bought."],
  improve: "Die less: 9 deaths in 31 minutes. Stay further back until their engage is used.",
});

export function scene(name: string | null): Snapshot {
  switch (name) {
    case "select":
      return base;
    case "problems":
      // Everything that can go wrong at once.
      return {
        ...base,
        has_key: false,
        pages_needed: [
          { id: 1, name: "My Jinx page" },
          { id: 2, name: "Ability Power" },
        ],
        view: {
          ...select,
          notices: [
            "No Anthropic key: advice comes from data and rules only.",
            "OP.GG could not be reached: some numbers are from an earlier visit.",
          ],
          pick: { best: null, others: [], source: "data", message: "Every champion in your groups is banned or taken.", thinking: false },
          support: { suggestions: [], message: "Your support has locked in.", note: null },
          lane: { my_support: null, enemy_adc: null, enemy_support: null, guessed: false, note: null, enemies: [] },
          runes: select.runes && { ...select.runes, applied: false, source: "data", reason: null, error: "All rune pages are in use. Choose one for Peel." },
        },
      };
    case "settings":
      return base;
    case "quiet":
      return { ...base, view: idle("quiet", "You are assigned jungle, and Peel only advises the ADC for now.") };
    case "game":
      return { ...base, view: { ...idle("in_game", ""), message: null, live } };
    case "lookup":
      return { ...base, view: idle("waiting", "Waiting for champion select."), lookup };
    case "reviews":
      return {
        ...base,
        view: idle("waiting", "Waiting for champion select."),
        helper,
        reviews: [review(1798000000, "Miss Fortune", true), review(1797900000, "Jinx", false), review(1797800000, "Kai'Sa", null)],
      };
    case "off":
      return { ...base, view: { ...idle("in_game", ""), message: null } };
    case "first":
      return {
        ...base,
        client_found: false,
        has_key: false,
        settings: { ...settings, role_groups: {}, support_riot_id: "", support_pool: [] },
        view: idle("waiting", "Waiting for League to start."),
      };
    default:
      return { ...base, view: idle("waiting", "Waiting for champion select.") };
  }
}
