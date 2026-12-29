import type { Card } from "./types";
export function others(card: Card): string[];
export function shortReason(card: Card): string;
export function correction(
  role: "adc" | "support" | "solo",
  id: number,
  lane: { enemy_adc: { id: number } | null; enemy_support: { id: number } | null },
): { adc?: number | null; support?: number | null; solo?: number };
