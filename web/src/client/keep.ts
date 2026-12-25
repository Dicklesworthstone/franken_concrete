/** Fetches the site's records once for each thread that asks for them. */
import { records, skies } from "../records";

declare const RECORDS: Record<string, string>;
/** The folder of the weather stations' hours. */
declare const HOURS: string;
const kept = new Map<string, Promise<any>>();
records.load = (name) => {
  if (!kept.has(name)) kept.set(name, fetch(RECORDS[name]!).then((r) => r.json()).catch((e) => (kept.delete(name), Promise.reject(e))));
  return kept.get(name)!;
};
skies.load = (station) => {
  const path = `${HOURS}/${station}.txt`;
  // A missing page would come back as a page, and the engine would refuse it for its digest.
  if (!kept.has(path)) kept.set(path, fetch(path).then((r) => (r.ok ? r.text() : Promise.reject(Error(`${path}: ${r.status}`)))).catch((e) => (kept.delete(path), Promise.reject(e))));
  return kept.get(path)!;
};
