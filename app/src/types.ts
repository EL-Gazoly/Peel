// The shapes the Rust side sends (crates/peel-core/src/view.rs and runner.rs).

export type Champ = { id: number; name: string; image: string };
export type Card = { champion: Champ; group: string; reasons: string[]; thin: boolean; games: number };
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
  reason: string | null;
  games: number;
  frozen: boolean;
  applied: boolean;
  applying: boolean;
  error: string | null;
};

export type View = {
  status: "waiting" | "quiet" | "in_game" | "select";
  message: string | null;
  notices: string[];
  patch: string;
  pick: { best: Card | null; others: Card[]; source: string; message: string | null; thinking: boolean };
  support: { suggestions: Card[]; message: string | null; note: string | null };
  lane: { my_support: Champ | null; enemy_adc: Champ | null; enemy_support: Champ | null; guessed: boolean; note: string | null; enemies: Champ[] };
  runes: Runes | null;
  games: number;
  low_data: boolean;
};

export type Settings = {
  role: string;
  role_groups: Record<string, number[][]>;
  support_riot_id: string;
  support_pool: number[];
  screen_inches: number;
  strip_scale: number;
  text_scale: number;
  animations: boolean;
  auto_apply: boolean;
  flash_on_f: boolean;
  ai_model: string;
  overwrite_page: number | null;
};

export type Snapshot = {
  view: View;
  settings: Settings;
  champions: Champ[];
  pages_needed: { id: number; name: string }[];
  has_key: boolean;
  client_found: boolean;
};
