/** Tables that `build.ts` writes from the folders: every figure, every machine, and the 3D stage of each that has one. */
declare module "virtual:figures" {
  import type { Figure } from "../figures/lib";
  export const figures: Record<string, () => Promise<{ default: Figure }>>;
}
declare module "virtual:machines" {
  import type { Machine } from "../machines/lib";
  export const machines: Record<string, () => Promise<{ default: Machine }>>;
}
declare module "virtual:labs" {
  import type { Lab, Stage } from "./labs/stage";
  type Open = (stage: Stage, choose: (values: Record<string, unknown>) => void, tell: (now: any) => void) => Promise<Lab>;
  export const labs: Record<string, () => Promise<{ default: Open }>>;
}
