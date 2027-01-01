// Fixed champion selects for tests and screenshots. Not real statistics.
import type { Champ, Helper, Icon, Live, Lookup, Review, Seat, Settings, Snapshot, View } from "./types";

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
  adc_riot_id: "",
  adc_pool: [222, 81],
  screen_inches: 34,
  strip_scale: 1,
  text_scale: 100,
  animations: false,
  auto_apply: true,
  flash_on_f: true,
  ai_model: "claude-sonnet-5-6",
  overwrite_page: null,
  open_with_league: true,
  league_folder: "",
  declined: [],
  live: { strip: false, items: false, plan: false, watch_out: false, fed: false, recall: false, timers: false, jungle: false, review: false },
  strip_at: null,
};

// Every rune of a tree, so that the page is drawn whole.
const row = (...ids: number[]): Icon[] => ids.map((id) => rune(id, `Rune ${id}`));
const lit = (rows: Icon[][], picked: Icon[]) =>
  rows.map((r) => r.map((icon) => picked.find((p) => p.id === icon.id) ?? icon));
const precision = [row(8005, 8008, 8021, 8010), row(9101, 9111, 8009), row(9104, 9105, 9103), row(8014, 8017, 8299)];
const inspiration = [row(8306, 8304, 8321), row(8313, 8352, 8345), row(8347, 8410, 8316)];
const keystones = [rune(8008, "Lethal Tempo"), rune(8009, "Presence of Mind"), rune(9103, "Legend: Bloodline"), rune(8014, "Coup de Grace", true)];
const minor = [rune(8345, "Biscuit Delivery", true), rune(8321, "Cash Back")];

const seat = (champion: Champ | null, role: string, extra: Partial<Seat> = {}): Seat => ({
  champion,
  role,
  you: false,
  support: false,
  lane: false,
  ...extra,
});
const bought = (id: number, name: string, cost: number) => ({ id, name, image: `item/${id}`, cost });

const option = (id: number, name: string, cost: number, win_rate: number | null, pick_rate: number | null, games: number, when: string | null, here = false, source = "OP.GG", notes: string[] = []) => ({
  item: bought(id, name, cost), win_rate, pick_rate, games, here, when, source, notes,
});
const share = (id: number, name: string, share: number) => ({ icon: { id, name, image: `item/${id}`, changed: false }, share });
// The widest case: four options, long names, and an answer the statistics do not list.
const slots = [
  { label: "First item against Caitlyn", options: [
    option(6672, "Kraken Slayer", 3000, 48, 13, 2070, "Most played overall.", true),
    option(2523, "Hexoptics C44", 2800, 53, 68, 10461, "Most played in this matchup, wins this matchup most."),
  ] },
  { label: "Fourth item", options: [
    option(3036, "Lord Dominik's Regards", 3300, 62, 47, 49635, "Ornn brings armour.", true, "U.GG", ["Skill Capped: 55% won, 30,274 games"]),
    option(3031, "Infinity Edge", 3500, 57, 23, 19941, null),
    option(3033, "Mortal Reminder", 3000, 58, 13, 14195, "Against healing.", false, "U.GG", ["OP.GG: 55% won, 11,757 games", "Picked by hand on Skill Capped"]),
  ] },
  { label: "Fifth item", options: [
    option(3026, "Guardian Angel", 3200, null, null, 0, "Zed can reach you.", true),
    option(3072, "Bloodthirster", 3400, 59, 26, 8967, "To heal in long fights."),
    option(3139, "Mercurial Scimitar", 3200, 60, 9, 2948, "Against heavy crowd control."),
    option(6673, "Immortal Shieldbow", 3000, 57, null, 1904, null, false, "Skill Capped"),
  ] },
];

const select: View = {
  mode: "rift",
  role: "adc",
  spells: [],
  augments: [],
  art: "splash/Kaisa_14",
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
      vs: { name: "Caitlyn", win_rate: 51, games: 12480 },
      with: { name: "Thresh", win_rate: 54, games: 3120 },
    },
    others: [
      { champion: jinx, group: "main", reasons: ["Wins 52% of 19,241 games against Caitlyn."], thin: true, games: 19241, vs: { name: "Caitlyn", win_rate: 52, games: 19241 }, with: { name: "Thresh", win_rate: 53, games: 4210 } },
      { champion: missFortune, group: "secondary", reasons: ["Heavy crowd control in lane and little way to dodge it."], thin: true, games: 8011, vs: { name: "Caitlyn", win_rate: 49, games: 8011 }, with: { name: "Thresh", win_rate: 48, games: 120 } },
      { champion: ezreal, group: "third", reasons: ["Can get away when Lux goes in."], thin: true, games: 15230, vs: { name: "Caitlyn", win_rate: 48, games: 15230 }, with: { name: "Thresh", win_rate: null, games: 0 } },
    ],
    source: "ai",
    message: null,
    thinking: false,
  },
  support: {
    suggestions: [
      { champion: thresh, group: "", reasons: ["Wins 52% of 9,877 games against Lux.", "Wins 54% with your Jinx."], thin: false, games: 9877, vs: { name: "Lux", win_rate: 52, games: 9877 }, with: { name: "Jinx", win_rate: 54, games: 4210 } },
      { champion: nautilus, group: "", reasons: ["Can jump on Lux."], thin: true, games: 0, vs: { name: "Lux", win_rate: null, games: 0 }, with: { name: "Jinx", win_rate: 51, games: 2890 } },
      { champion: lulu, group: "", reasons: ["Comfort, all roles: 63 games, 49% won."], thin: false, games: 9156, vs: { name: "Lux", win_rate: 50, games: 9156 }, with: { name: "Jinx", win_rate: 53, games: 6044 } },
    ],
    message: null,
    note: "From your saved support's profile (their name is hidden here).",
  },
  lane: { my_support: null, enemy_adc: caitlyn, enemy_support: lux, opponent: null, guessed: true,
    note: "Expect poke from range: take short trades when their spells are down and do not stand behind minions.",
    enemies: [caitlyn, lux] },
  live: null,
  runes: {
    champion: kaisa,
    primary_tree: rune(8000, "Precision"),
    primary: keystones,
    primary_rows: lit(precision, keystones),
    secondary_tree: rune(8300, "Inspiration"),
    secondary: minor,
    secondary_rows: lit(inspiration, minor),
    shards: [shard(5005, "Attack Speed"), shard(5008, "Adaptive Force"), shard(5011, "Health")],
    spells: [spell(7, "Heal", true), spell(4, "Flash")],
    source: "ai",
    reason: "Caitlyn and Lux trade from range, so take Biscuits and Heal to last the lane.",
    spell_note: "Consider Exhaust: Zed can reach you, and it cuts the damage they deal.",
    candidates: [
      { label: "Most played overall, most played in this matchup", keystone: rune(8008, "Lethal Tempo"), secondary_tree: rune(8300, "Inspiration"),
        other: ["Cut Down", "Triple Tonic", "Cash Back"], numbers: "49% won, 1,209 games against Caitlyn", here: false },
      { label: "Wins this matchup most", keystone: rune(8008, "Lethal Tempo"), secondary_tree: rune(8300, "Inspiration"),
        other: [], numbers: "56% won, 301 games against Caitlyn", here: true },
      { label: "Recommended by U.GG", keystone: rune(9923, "Hail of Blades"), secondary_tree: rune(8300, "Inspiration"),
        other: ["Hail of Blades"], numbers: "51% won, 97,223 games against everyone", here: false },
    ],
    games: 42642,
    frozen: true,
    applied: true,
    applying: false,
    error: null,
  },
  games: 12480,
  low_data: true,
  team: {
    mine: [
      seat(champ(516, "Ornn"), "Top"),
      seat(champ(254, "Vi"), "Jungle"),
      seat(champ(103, "Ahri"), "Mid"),
      seat(kaisa, "Bot", { you: true }),
      seat(null, "Support", { support: true }),
    ],
    theirs: [
      seat(champ(122, "Darius"), ""),
      seat(champ(64, "Lee Sin", "LeeSin"), ""),
      seat(champ(134, "Syndra"), ""),
      seat(caitlyn, "", { lane: true }),
      seat(lux, "", { lane: true }),
    ],
  },
  verdict: { title: "Play safe", why: "They poke" },
  plan: [
    { title: "Early", text: "Play safe early (47% of games won against Caitlyn)." },
    { title: "Trading", text: "Trade just after their poke misses, and keep your health up." },
    { title: "The wave", text: "Let the wave come to you and freeze it near your tower." },
    { title: "Power spikes", text: "Level 2 and level 6 are the all-in moments." },
  ],
  watch_out: [
    { champion: lux, key: "Q", ability: "Light Binding", text: "Lux releases a sphere of light that binds and deals damage to up to two enemy units.", image: "ability/LuxLightBinding" },
    { champion: caitlyn, key: "W", ability: "Yordle Snap Trap", text: "Caitlyn sets a trap that roots the first enemy champion to step on it.", image: "ability/CaitlynW" },
  ],
  build: {
    champion: kaisa,
    starter: [bought(1055, "Doran's Blade", 450), bought(2003, "Health Potion", 50)],
    order: [
      bought(6672, "Kraken Slayer", 3000),
      bought(3006, "Berserker's Greaves", 1100),
      bought(3124, "Guinsoo's Rageblade", 3000),
      bought(3115, "Nashor's Tooth", 2900),
      bought(3036, "Lord Dominik's Regards", 3300),
      bought(3026, "Guardian Angel", 3200),
    ],
    slots,
    top: {
      games: 95, win_rate: 53,
      items: [share(3124, "Guinsoo's Rageblade", 81), share(3115, "Nashor's Tooth", 74), share(6672, "Kraken Slayer", 62),
        share(3089, "Rabadon's Deathcap", 31), share(3157, "Zhonya's Hourglass", 28), share(3026, "Guardian Angel", 12)],
      keystones: [{ icon: rune(8008, "Lethal Tempo"), share: 78 }, { icon: rune(9923, "Hail of Blades"), share: 22 }],
    },
    games: 3400,
    notes: ["Lord Dominik's Regards: Ornn brings armour.", "Guardian Angel: Zed can reach you."],
    source: "data",
    max_order: [
      { key: "Q", name: "Icathian Rain", image: "ability/KaisaQ" },
      { key: "E", name: "Supercharge", image: "ability/KaisaE" },
      { key: "W", name: "Void Seeker", image: "ability/KaisaW" },
    ],
    upgrade: false,
  },
  damage: { physical: 3, magic: 2, mixed: 0 },
};

const champions = [caitlyn, ezreal, jinx, kaisa, lulu, lux, missFortune, nautilus, thresh, champ(238, "Zed")];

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
  goal: null,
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
  champion: kaisa,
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
    slots,
    next: "Next: Runaan's Hurricane (900)",
    notes: ["Runaan's Hurricane is next: you hold Zeal."],
    games: 12480,
    source: "ai",
  },
  plan: {
    phase: "early",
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
    { champion: lux, key: "Q", ability: "Light Binding", text: "Lux releases a sphere of light that binds and deals damage to up to two enemy units.", image: "ability/LuxLightBinding" },
    { champion: caitlyn, key: "W", ability: "Yordle Snap Trap", text: "Caitlyn sets a trap that roots the first enemy champion to step on it.", image: "ability/CaitlynW" },
  ],
  players: [
    { champion: missFortune, enemy: true, score: "7/1/3", note: "Do not trade with them alone." },
    { champion: kaisa, enemy: false, score: "5/0/2", note: "You are ahead: press it, but do not die." },
  ],
  whereabouts: [
    { role: "Jungle", champion: "Amumu", text: "probably bot side, seen 14:20" },
    { role: "Mid", champion: "Syndra", text: "unknown" },
    { role: "Support", champion: "Lux", text: "dead, back 14:40" },
  ],
  alerts: [
    { kind: "objective", text: "Dragon at 15:00: push your wave, then move" },
    { kind: "recall", text: "Recall when the wave allows: gold for Runaan's Hurricane" },
    { kind: "macro", text: "Their bot is down: push, take plates, recall" },
  ],
  strip: { next: null, lines: [] },
  notices: [],
  abyss: false,
  augments: [],
};

const bare = { team: { mine: [], theirs: [] }, verdict: null, plan: [], watch_out: [], build: null, damage: null };

const idle = (status: View["status"], message: string): View => ({
  ...select,
  ...bare,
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
  costs: ["3 deaths to their jungler before 14:00.", "2 deaths in the minute before they took an objective."],
});

// Longest names and texts, as OP.GG words them.
const augments = [
  { name: "Ultimate Awakening", text: "Gain 30 Ultimate Ability Haste. After using your Ultimate, refresh your basic abilities and gain 300 basic ability haste for 15s. (20s Cooldown)" },
  { name: "Gift of the Drowned", text: "Bonus Health is converted into Lethality. Gain 10 - 25 Lethality." },
  { name: "Back To Basics", text: "Gain increased Ability Damage, Healing, Shielding, and Ability Haste, but you cannot use your Ultimate Ability." },
  { name: "Omni Soul", text: "Gain 3 random Dragon Souls." },
];

const onBench = (champion: Champ, rate: number, games: number) => ({
  champion,
  group: "",
  reasons: [`${rate}% of ARAM games won`],
  thin: false,
  games,
  vs: null,
  with: null,
});

const aram: View = {
  ...select,
  ...bare,
  mode: "aram",
  team: {
    mine: [kaisa, missFortune, thresh, lux, nautilus].map((c) => seat(c, "", { you: c === kaisa })),
    theirs: [],
  },
  pick: {
    best: onBench(kaisa, 48, 98234),
    others: [onBench(caitlyn, 53, 88120), onBench(ezreal, 49, 150321), onBench(jinx, 47, 167434)],
    source: "aram",
    message: null,
    thinking: false,
  },
  support: { suggestions: [], message: null, note: null },
  lane: { my_support: null, enemy_adc: null, enemy_support: null, opponent: null, guessed: false, note: null, enemies: [] },
  verdict: { title: "Swap for Caitlyn", why: "It wins 53% of ARAM games, yours 48%." },
  build: select.build && { ...select.build, notes: [], slots: [], top: null },
  runes: select.runes && {
    ...select.runes,
    source: "data",
    reason: null,
    spell_note: null,
    candidates: [],
    primary: select.runes.primary.map((i) => ({ ...i, changed: false })),
    secondary: select.runes.secondary.map((i) => ({ ...i, changed: false })),
    spells: [spell(32, "Mark"), spell(4, "Flash")],
  },
};

const mayhem: View = {
  ...aram,
  mode: "mayhem",
  runes: null,
  spells: [spell(4, "Flash"), spell(32, "Mark")],
  augments,
};

const zed = champ(238, "Zed");
const card = (champion: Champ, group: string, reason: string, rate: number, into: string, games: number) => ({
  champion,
  group,
  reasons: [reason],
  thin: false,
  games,
  vs: { name: into, win_rate: rate, games },
  with: { name: "Vi", win_rate: rate - 1, games: 1840 },
});

// Runes, spells, build and lane plan that belong to the champion on show.
function playing(champion: Champ, second: Icon, items: [number, string, number][], plan: [string, string][], starter: [number, string, number]) {
  return {
    runes: select.runes && {
      ...select.runes,
      champion,
      source: "data",
      reason: null,
      spell_note: null,
      candidates: [],
      spells: [second, spell(4, "Flash")],
      primary: select.runes.primary.map((i) => ({ ...i, changed: false })),
      secondary: select.runes.secondary.map((i) => ({ ...i, changed: false })),
    },
    build: select.build && {
      ...select.build,
      slots: [],
      top: null,
      champion,
      starter: [bought(...starter)],
      order: items.map((i) => bought(...i)),
      notes: [],
      max_order: ["Q", "E", "W"].map((key) => ({ key, name: `${champion.name} ${key}`, image: `ability/${champion.id}${key}` })),
    },
    plan: plan.map(([title, text]) => ({ title, text })),
    watch_out: [],
  };
}

// Playing support: the bot lane again, with the ADC to ask.
const supportSelect: View = {
  ...select,
  role: "support",
  ...playing(
    thresh,
    spell(14, "Ignite"),
    [[3190, "Locket of the Iron Solari", 2200], [3111, "Mercury's Treads", 1250], [3109, "Knight's Vow", 2300]],
    [
      ["Early", "Play safe until you have your hook."],
      ["Trading", "Hook when their poke is down."],
      ["The wave", "Keep it near your tower and ward the river."],
      ["Power spikes", "Level 2 and level 6 are the all-in moments."],
    ],
    [3865, "World Atlas", 400],
  ),
  pick: {
    best: card(thresh, "main", "Can peel against Lux.", 52, "Lux", 9877),
    others: [card(lulu, "main", "Wins 54% with Jinx.", 49, "Lux", 6320), card(nautilus, "secondary", "Can jump on Lux.", 51, "Lux", 4410)],
    source: "data",
    message: null,
    thinking: false,
  },
  support: {
    suggestions: [
      { champion: jinx, group: "", reasons: ["Wins 51% of 19,241 games against Caitlyn."], thin: false, games: 19241, vs: { name: "Caitlyn", win_rate: 51, games: 15230 }, with: { name: "Thresh", win_rate: 54, games: 2210 } },
      { champion: ezreal, group: "", reasons: ["Wins 54% with your Thresh."], thin: false, games: 15230, vs: { name: "Caitlyn", win_rate: 50, games: 15230 }, with: { name: "Thresh", win_rate: 54, games: 2210 } },
    ],
    message: null,
    note: "From the champions saved in Settings.",
  },
  team: {
    mine: [seat(champ(516, "Ornn"), "Top"), seat(champ(254, "Vi"), "Jungle"), seat(champ(103, "Ahri"), "Mid"), seat(null, "Bot", { support: true }), seat(thresh, "Support", { you: true })],
    theirs: select.team.theirs,
  },
};

// A lane of one: one opponent, and a team need in place of names.
const midSelect: View = {
  ...select,
  role: "mid",
  ...playing(
    lux,
    spell(12, "Teleport"),
    [[6655, "Luden's Companion", 2750], [3020, "Sorcerer's Shoes", 1100], [3089, "Rabadon's Deathcap", 3500]],
    [
      ["Early", "Hold the wave and keep away from their shurikens."],
      ["Trading", "Bind them when they jump in."],
      ["The wave", "Clear from range, then ward a side."],
      ["Power spikes", "Level 6 is the first big moment: know whose ultimate wins."],
    ],
    [1056, "Doran's Ring", 400],
  ),
  pick: {
    best: card(lux, "main", "Adds magic damage your team lacks.", 53, "Zed", 12480),
    others: [card(champ(103, "Ahri"), "secondary", "Can answer Zed.", 49, "Zed", 8011)],
    source: "data",
    message: null,
    thinking: false,
  },
  support: { suggestions: [], message: "Ask your team for a frontline and a way to start fights.", note: null },
  lane: { my_support: null, enemy_adc: null, enemy_support: null, opponent: zed, guessed: true, note: "Expect them to look for an all-in: stay back until their engage is used, then hit back.", enemies: [zed, lux, champ(122, "Darius")] },
  team: {
    mine: [seat(champ(122, "Darius"), "Top"), seat(champ(254, "Vi"), "Jungle"), seat(lux, "Mid", { you: true }), seat(kaisa, "Bot"), seat(null, "Support")],
    theirs: [seat(champ(516, "Ornn"), ""), seat(champ(64, "Lee Sin", "LeeSin"), ""), seat(zed, "", { lane: true }), seat(caitlyn, ""), seat(thresh, "")],
  },
};

const vi = champ(254, "Vi");
const leeSin = champ(64, "Lee Sin", "LeeSin");
const darius = champ(122, "Darius");
const ornn = champ(516, "Ornn");

const jungleSelect: View = {
  ...midSelect,
  role: "jungle",
  ...playing(
    vi,
    spell(11, "Smite"),
    [[3071, "Black Cleaver", 3000], [3047, "Plated Steelcaps", 1200], [3053, "Sterak's Gage", 3200]],
    [
      ["Early", "Finish your first clear, then look for a gank."],
      ["Ganks", "Gank early and often: you reach your targets."],
      ["Objectives", "Be on the objective's side of the map before it appears."],
      ["Their jungler", "Lee Sin ganks hard: ward their way in and be ready to countergank."],
    ],
    [1103, "Mosstomper Seedling", 450],
  ),
  pick: { best: card(vi, "main", "Can start fights your team cannot.", 51, "Lee Sin", 9120), others: [], source: "data", message: null, thinking: false },
  support: { suggestions: [], message: "Ask your team for magic damage and a frontline.", note: null },
  lane: { ...midSelect.lane, opponent: leeSin, note: null, enemies: [leeSin, zed, darius] },
  team: {
    mine: [seat(darius, "Top"), seat(vi, "Jungle", { you: true }), seat(lux, "Mid"), seat(kaisa, "Bot"), seat(thresh, "Support")],
    theirs: [seat(ornn, ""), seat(leeSin, "", { lane: true }), seat(zed, ""), seat(caitlyn, ""), seat(nautilus, "")],
  },
};

const topSelect: View = {
  ...midSelect,
  role: "top",
  ...playing(
    ornn,
    spell(12, "Teleport"),
    [[3068, "Sunfire Aegis", 2700], [3047, "Plated Steelcaps", 1200], [3075, "Thornmail", 2450]],
    [
      ["Early", "Play safe until you have two items' worth of armour."],
      ["Trading", "Trade when their pull is down."],
      ["The wave", "Keep it on your side and ward the river."],
      ["Power spikes", "Level 6 is the first big moment: know whose ultimate wins."],
    ],
    [1054, "Doran's Shield", 450],
  ),
  pick: { best: card(ornn, "main", "Adds the frontline your team lacks.", 52, "Darius", 7430), others: [], source: "data", message: null, thinking: false },
  support: { suggestions: [], message: "Ask your team for magic damage.", note: null },
  lane: { ...midSelect.lane, opponent: darius, enemies: [darius, leeSin, zed] },
  team: {
    mine: [seat(ornn, "Top", { you: true }), seat(vi, "Jungle"), seat(lux, "Mid"), seat(kaisa, "Bot"), seat(thresh, "Support")],
    theirs: [seat(darius, "", { lane: true }), seat(leeSin, ""), seat(zed, ""), seat(caitlyn, ""), seat(nautilus, "")],
  },
};

export function scene(name: string | null): Snapshot {
  switch (name) {
    case "support":
      return { ...base, view: supportSelect };
    case "mid":
      return { ...base, view: midSelect };
    case "jungle":
      return { ...base, view: jungleSelect };
    case "top":
      return { ...base, view: topSelect };
    case "midlookup":
      return {
        ...base,
        settings: { ...settings, role: "mid" },
        view: idle("waiting", "Waiting for champion select."),
        lookup: { ...lookup, champion: lux, position: "mid", enemy_adc: 238, enemy_support: null, matchup: against(zed, 53, 12480), notes: [] },
      };
    case "select":
      return { ...base, goal: { habit: "objective", text: "Stay alive when an objective is coming.", why: "You died just before they took an objective in 4 of your last 6 games." } };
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
          ...bare,
          team: {
            mine: [seat(null, "Bot", { you: true }), seat(thresh, "Support", { support: true })],
            theirs: [],
          },
          notices: [
            "No Anthropic key: advice comes from data and rules only.",
            "OP.GG could not be reached: some numbers are from an earlier visit.",
          ],
          pick: { best: null, others: [], source: "data", message: "Every champion in your groups is banned or taken.", thinking: false },
          support: { suggestions: [], message: "Your support has locked in.", note: null },
          lane: { my_support: null, enemy_adc: null, enemy_support: null, opponent: null, guessed: false, note: null, enemies: [] },
          runes: select.runes && { ...select.runes, applied: false, source: "data", reason: null, error: "All rune pages are in use. Choose one for Peel." },
        },
      };
    case "aram":
      return { ...base, view: aram };
    case "mayhem":
      return { ...base, view: mayhem };
    case "mayhemgame":
      return {
        ...base,
        view: {
          ...idle("in_game", ""),
          message: null,
          live: {
            ...live,
            abyss: true,
            plan: null,
            augments,
            items: live.items && { ...live.items, steps: live.items.steps.map((s) => ({ ...s, reason: null, alternative: null })), slots: [] },
            alerts: [{ kind: "threat", text: "Miss Fortune is fed (7/1): keep your distance" }],
          },
        },
      };
    case "settings":
      return base;
    case "quiet":
      return { ...base, view: idle("quiet", "Peel only helps on Summoner's Rift and the Howling Abyss.") };
    case "game":
      return { ...base, view: { ...idle("in_game", ""), message: null, live } };
    case "lookup":
      return { ...base, view: idle("waiting", "Waiting for champion select."), lookup };
    case "reviews":
      return {
        ...base,
        view: idle("waiting", "Waiting for champion select."),
        helper,
        goal: { habit: "objective", text: "Stay alive when an objective is coming.", why: "You died just before they took an objective in 4 of your last 6 games." },
        reviews: [review(1798000000, "Miss Fortune", true), review(1797900000, "Jinx", false), review(1797800000, "Kai'Sa", null)],
      };
    case "twins":
      // One for All: two of one champion on a team.
      return {
        ...base,
        view: {
          ...idle("in_game", ""),
          message: null,
          live: { ...live, players: [live.players[0], live.players[0]], watch_out: [live.watch_out[0], live.watch_out[0]] },
        },
      };
    case "noitems":
      // Live help on, item order off.
      return { ...base, view: { ...idle("in_game", ""), message: null, live: { ...live, items: null, strip: { next: null, lines: [] } } } };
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
