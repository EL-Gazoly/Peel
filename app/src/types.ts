// The shapes the Rust side sends (crates/peel-core/src/view.rs and runner.rs).

export type Champ = { id: number; name: string; image: string };
export type Card = {
  champion: Champ;
  group: string;
  reasons: string[];
  thin: boolean;
  games: number;
  vs: Rate | null;
  with: Rate | null;
};
export type Rate = { name: string; win_rate: number | null; games: number };
export type Seat = { champion: Champ | null; role: string; you: boolean; support: boolean; lane: boolean };
export type ItemCost = { id: number; name: string; image: string; cost: number };
export type Slot = {
  label: string;
  options: {
    item: ItemCost;
    win_rate: number | null;
    pick_rate: number | null;
    games: number;
    source: string;
    notes: string[];
    here: boolean;
    when: string | null;
  }[];
};
type Share = { icon: Icon; share: number };
export type Build = {
  champion: Champ;
  starter: ItemCost[];
  order: ItemCost[];
  slots: Slot[];
  top: { games: number; win_rate: number; items: Share[]; keystones: Share[] } | null;
  games: number;
  notes: string[];
  source: string;
  max_order: { key: string; name: string; image: string }[];
  upgrade: boolean;
};
export type WatchOut = { champion: Champ; key: string; ability: string; text: string; image: string };
export type Icon = { id: number; name: string; image: string; changed: boolean };

export type Runes = {
  champion: Champ;
  primary_tree: Icon;
  primary: Icon[];
  secondary_tree: Icon;
  secondary: Icon[];
  shards: Icon[];
  spells: Icon[];
  source: string;
  primary_rows: Icon[][];
  secondary_rows: Icon[][];
  reason: string | null;
  spell_note: string | null;
  candidates: { label: string; keystone: Icon; secondary_tree: Icon; other: string[]; numbers: string; here: boolean }[];
  games: number;
  frozen: boolean;
  applied: boolean;
  applying: boolean;
  error: string | null;
};

export type Augment = { name: string; text: string };

export type View = {
  mode: string;
  role: string;
  spells: Icon[];
  augments: Augment[];
  art?: string | null;
  status: "waiting" | "quiet" | "in_game" | "select";
  message: string | null;
  notices: string[];
  patch: string;
  pick: { best: Card | null; others: Card[]; source: string; message: string | null; thinking: boolean };
  support: { suggestions: Card[]; message: string | null; note: string | null };
  lane: { my_support: Champ | null; enemy_adc: Champ | null; enemy_support: Champ | null; opponent: Champ | null; guessed: boolean; note: string | null; enemies: Champ[] };
  runes: Runes | null;
  team: { mine: Seat[]; theirs: Seat[] };
  verdict: { title: string; why: string | null } | null;
  plan: { title: string; text: string }[];
  watch_out: WatchOut[];
  build: Build | null;
  damage: { physical: number; magic: number; mixed: number } | null;
  live: Live | null;
  games: number;
  low_data: boolean;
};

export type ItemIcon = { id: number; name: string; image: string };

export type Live = {
  art?: string | null;
  patch: string;
  champion: Champ | null;
  message: string | null;
  loading: boolean;
  items: {
    starter: ItemIcon[];
    steps: { item: ItemIcon; owned: boolean; next: boolean; reason: string | null; alternative: string | null }[];
    slots: Slot[];
    next: string | null;
    notes: string[];
    games: number;
    source: string;
  } | null;
  plan: { phase: "early" | "mid" | "late"; lines: string[]; source: string; games: number | null } | null;
  watch_out: WatchOut[];
  abyss: boolean;
  augments: Augment[];
  players: { champion: Champ; enemy: boolean; score: string; note: string }[];
  alerts: { kind: string; text: string }[];
  whereabouts: { role: string; champion: string; text: string }[];
  strip: { next: string | null; lines: string[] };
  notices: string[];
};

export type Switches = Record<"strip" | "items" | "plan" | "watch_out" | "fed" | "recall" | "timers" | "jungle" | "review", boolean>;

export type Settings = {
  role: string;
  role_groups: Record<string, number[][]>;
  support_riot_id: string;
  support_pool: number[];
  adc_riot_id: string;
  adc_pool: number[];
  screen_inches: number;
  strip_scale: number;
  text_scale: number;
  animations: boolean;
  auto_apply: boolean;
  flash_on_f: boolean;
  ai_model: string;
  overwrite_page: number | null;
  live: Switches;
  strip_at: [number, number] | null;
  open_with_league: boolean;
  league_folder: string;
  declined: [number, number][];
};

export type Snapshot = {
  view: View;
  settings: Settings;
  champions: Champ[];
  pages_needed: { id: number; name: string }[];
  has_key: boolean;
  client_found: boolean;
  lookup: Lookup | null;
  helper: Helper | null;
  reviews: Review[];
  goal: Goal | null;
};

export type Matchup = { champion: Champ; win_rate: number; games: number };

export type Lookup = {
  champion: Champ;
  position: string;
  patch: string;
  enemy_adc: number | null;
  enemy_support: number | null;
  loading: boolean;
  matchup: Matchup | null;
  best: Matchup[];
  worst: Matchup[];
  runes: Icon[];
  spells: Icon[];
  rune_games: number;
  items: ItemIcon[];
  item_games: number;
  advice: string[];
  notes: string[];
  explanation: string[];
  explaining: boolean;
  can_explain: boolean;
  error: string | null;
};

export type Helper = {
  patch: string;
  up: Champ;
  up_group: string;
  up_rate: number;
  up_games: number;
  down: Champ;
  down_group: string;
  down_rate: number;
  down_games: number;
};

export type Goal = { habit: string; text: string; why: string };

export type Review = {
  role: string;
  champion_id: number;
  champion: string;
  started: number;
  minutes: number;
  won: boolean | null;
  kills: number;
  deaths: number;
  assists: number;
  creeps: number;
  followed: string[];
  improve: string;
  costs: string[];
};
