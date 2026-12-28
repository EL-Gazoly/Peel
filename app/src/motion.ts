// Short entrances with Motion. Content is usable from the first frame: only
// opacity and position move.
import { animate } from "motion";

let enabled = true;
export function setMotion(on: boolean): void {
  enabled = on;
}

const still = () => !enabled || matchMedia("(prefers-reduced-motion: reduce)").matches || document.hidden;

/** `{@attach appear}` on an element that has just arrived or changed. */
export function appear(node: HTMLElement) {
  if (still()) return;
  const token = getComputedStyle(node).getPropertyValue("--motion-slow");
  const duration = (parseFloat(token) || 200) / 1000;
  const animation = animate(node, { opacity: [0, 1], y: [8, 0] }, { duration, ease: "easeOut" });
  return () => animation.stop();
}
