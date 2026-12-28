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

export function imageUrl(image: string): string {
  return inApp ? convertFileSrc(image, "peelimg") : `/img/${image}`;
}
