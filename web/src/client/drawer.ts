/** The worker that builds and draws every 3D stage, so that the page itself always answers at once. */
import { openLab } from "./labs";
import { press } from "./labs/stage";
import { paper } from "../models/paper";
import { hide, page } from "./page";
import { sure } from "./sure";

const here = self as unknown as { onmessage: ((e: MessageEvent<{ hidden?: boolean; open?: string; canvas?: OffscreenCanvas; port?: MessagePort }>) => void) | null; postMessage(m: { able: boolean }): void };
here.onmessage = ({ data }) => {
  if (data.hidden !== undefined) hide(data.hidden);
  if (data.open) void openLab(data.open, data.canvas!, data.port!);
};
/** Fails when there is no drawing here. */
const ask = async () => {
  if (!page.alone) press();
  // The stage's own canvas has yet to come, so this only asks.
  else if (!paper(1, 1).getContext("webgl2")) throw Error("No WebGL");
};
/**
 * Some browsers have the canvas but not WebGL on it, and then the page draws for itself, which makes it stutter. One that has
 * WebGL may still refuse it, while the graphics card is only just starting, and give it a moment later. So it is asked again.
 */
const waits = "WebGL2RenderingContext" in self ? [100, 300, 700, 1500, 3000] : [];
void sure(ask, waits).then(
  () => here.postMessage({ able: true }),
  () => here.postMessage({ able: false }),
);
