import type { Champ } from "./types";
export declare const plain: (name: string) => string;
export declare function matching(champions: Champ[], typed: string, taken?: number[]): Champ[];
export const ROLES: [string, string][];
