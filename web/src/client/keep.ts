/** Fetches the site's records once for each thread that asks for them. */
import { records, skies } from "../records";
import { bring } from "./sure";

declare const RECORDS: Record<string, string>;
/** The folder of the weather stations' hours. */
declare const HOURS: string;
const kept = new Map<string, Promise<any>>();
records.load = (name) => {
  if (!kept.has(name)) kept.set(name, bring(RECORDS[name]!, (r) => r.json()).catch((e) => (kept.delete(name), Promise.reject(e))));
  return kept.get(name)!;
};
skies.load = (station) => {
  const path = `${HOURS}/${station}.txt`;
  // A missing page would come back as a page, and the engine would refuse it for its digest.
  if (!kept.has(path)) kept.set(path, bring(path, (r) => r.text()).catch((e) => (kept.delete(path), Promise.reject(e))));
  return kept.get(path)!;
};
