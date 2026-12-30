// The one place that talks to Rust. In a plain browser (tests, screenshots) it
// plays a fixed scene instead, chosen with ?scene=.
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { scene } from "./scenes";
import type { Snapshot } from "./types";

const inApp = "__TAURI_INTERNALS__" in window;

export async function subscribe(show: (snapshot: Snapshot) => void): Promise<void> {
  if (!inApp) {
    show(scene(new URLSearchParams(location.search).get("scene")));
    return;
  }
  await listen<Snapshot>("snapshot", (event) => show(event.payload));
  show(await invoke<Snapshot>("get_snapshot"));
}

/** Runs a command; the answer is an error message, or "" if it worked. */
export async function send(command: string, args?: Record<string, unknown>): Promise<string> {
  if (!inApp) return "";
  try {
    await invoke(command, args);
    return "";
  } catch (e) {
    return String(e);
  }
}

/** Only Windows lets the player say where League is; on a Mac it is in Applications. */
export const onWindows = navigator.userAgent.includes("Windows");

/** The League folder the player picked ("" if they closed the box), or why it will not do. */
export async function pickLeague(): Promise<{ folder: string; failure: string }> {
  if (!inApp) return { folder: "", failure: "" };
  try {
    return { folder: (await invoke<string | null>("pick_league")) ?? "", failure: "" };
  } catch (e) {
    return { folder: "", failure: String(e) };
  }
}

/** The two hues of a splash art, or null if it has none. A browser scene takes them from ?hues=. */
export async function skinHues(picture: string): Promise<[number, number] | null> {
  if (!inApp) {
    const [main, second] = new URLSearchParams(location.search).get("hues")?.split(",").map(Number) ?? [];
    return second === undefined ? null : [main, second];
  }
  return invoke<[number, number] | null>("skin_hues", { picture }).catch(() => null);
}

export function imageUrl(image: string): string {
  return inApp ? convertFileSrc(image, "peelimg") : `/img/${image}`;
}
