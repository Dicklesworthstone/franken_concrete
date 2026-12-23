/** The worker that builds and draws every 3D stage, so that the page itself always answers at once. */
import { openLab } from "./labs";
import { press } from "./labs/stage";
import { hide } from "./page";

const here = self as unknown as { onmessage: ((e: MessageEvent<{ hidden?: boolean; open?: string; canvas?: OffscreenCanvas; port?: MessagePort }>) => void) | null; postMessage(m: { able: boolean }): void };
here.onmessage = ({ data }) => {
  if (data.hidden !== undefined) hide(data.hidden);
  if (data.open) void openLab(data.open, data.canvas!, data.port!);
};
// Some browsers have the canvas but not WebGL on it. The page then draws for itself.
let able = true;
try {
  press();
} catch {
  able = false;
}
here.postMessage({ able });
