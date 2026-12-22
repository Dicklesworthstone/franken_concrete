declare module "virtual:figures" {
  import type { Figure } from "../figures/lib";
  export const figures: Record<string, () => Promise<{ default: Figure }>>;
}
