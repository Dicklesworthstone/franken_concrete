/** The worker that builds and draws every 3D stage, so that the page itself always answers at once. */
import { openLab } from "./labs";
import { press } from "./labs/stage";
import { paper } from "../models/paper";
import { hide, page } from "./page";

const here = self as unknown as { onmessage: ((e: MessageEvent<{ hidden?: boolean; open?: string; canvas?: OffscreenCanvas; port?: MessagePort }>) => void) | null; postMessage(m: { able: boolean }): void };
here.onmessage = ({ data }) => {
  if (data.hidden !== undefined) hide(data.hidden);
  if (data.open) void openLab(data.open, data.canvas!, data.port!);
};
// Some browsers have the canvas but not WebGL on it. The page then draws for itself.
let able = true;
try {
  if (!page.alone) press();
  // The stage's own canvas has yet to come, so this only asks.
  else if (!paper(1, 1).getContext("webgl2")) able = false;
} catch {
  able = false;
}
here.postMessage({ able });
