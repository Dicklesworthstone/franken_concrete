/** The helper that grows trees and unpacks their leaves, so that the thread which draws never has to. */
import type { Lod, Species } from "../models/species";
import { growFor } from "../models/trees";
import { unpack } from "./sheets";

export type Asked = { paint: [species: Species, fine: boolean] } | { grow: [species: Species, seed: number, lod: Lod, open: boolean] };

const here = self as unknown as { onmessage: ((e: MessageEvent<Asked & { id: number }>) => void) | null; postMessage(m: unknown, over?: Transferable[]): void };
/** The numbers in what was made, which change hands without being copied. */
function buffers(o: unknown, all = new Set<Transferable>()) {
  if (ArrayBuffer.isView(o)) all.add(o.buffer as ArrayBuffer);
  else if (o && typeof o === "object") for (const v of Object.values(o)) buffers(v, all);
  return all;
}
here.onmessage = async ({ data }) => {
  const { id } = data;
  try {
    const made = "paint" in data ? await unpack(...data.paint) : growFor(...data.grow);
    here.postMessage({ id, made }, [...buffers(made)]);
  } catch (error) {
    here.postMessage({ id, error: String(error) });
  }
};
