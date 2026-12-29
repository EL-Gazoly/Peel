export const DEFAULT_PAIR: [number, number];
export const PAIRS: Record<string, [number, number]>;
export function pairFor(name: string | undefined): [number, number];
export function hues(name: string | undefined, skin?: [number, number] | null): string;
export function pictureFor(champion: { name: string; image: string } | null | undefined, art: string | null | undefined): string | null;
