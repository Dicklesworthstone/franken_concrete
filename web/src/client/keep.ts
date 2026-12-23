/** Fetches the site's records once for each thread that asks for them. */
import { records } from "../records";

declare const RECORDS: Record<string, string>;
const kept = new Map<string, Promise<any>>();
records.load = (name) => {
  if (!kept.has(name)) kept.set(name, fetch(RECORDS[name]!).then((r) => r.json()).catch((e) => (kept.delete(name), Promise.reject(e))));
  return kept.get(name)!;
};
