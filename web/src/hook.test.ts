/** What hangs on the tower crane's hook, on the fine site and on the coarse one that phones draw. */
import { expect, test } from "bun:test";
import * as THREE from "three";
import { LOAD } from "./models/crane-size";
import { hookAt, makeJobsite, type JobsitePose } from "./models/jobsite";

/** How wide what can be seen under the hook's saddle is, looked at from every side: at most and at least. */
function hanging(site: ReturnType<typeof makeJobsite>, pose: Partial<JobsitePose>) {
  site.set({ crane: { ...hookAt(9.5, 24.5, -4), swingOut: 0, swingSide: 0, turn: 0 }, ...pose });
  site.group.updateMatrixWorld(true);
  const saddle = site.crane.hook().add(site.crane.group.position);
  const [p, one] = [new THREE.Vector3(), new THREE.Matrix4()];
  const spots: [x: number, z: number][] = [];
  site.crane.group.traverseVisible((o) => {
    if (!(o instanceof THREE.Mesh)) return;
    const at = o.geometry.getAttribute("position");
    for (let k = 0; k < (o instanceof THREE.InstancedMesh ? o.count : 1); k++) {
      if (o instanceof THREE.InstancedMesh) o.getMatrixAt(k, one);
      else one.identity();
      for (let i = 0; i < at.count; i++) {
        p.fromBufferAttribute(at, i).applyMatrix4(one).applyMatrix4(o.matrixWorld).sub(saddle);
        if (Math.hypot(p.x, p.z) > 4 || p.y > -0.6 || p.y < -LOAD.bucket.height - 0.4) continue;
        spots.push([p.x, p.z]);
      }
    }
  });
  const widths = Array.from({ length: 90 }, (_, i) => {
    const [c, s] = [Math.cos((i * Math.PI) / 90), Math.sin((i * Math.PI) / 90)];
    const along = spots.map(([x, z]) => x * c + z * s);
    return along.reduce((a, b) => Math.max(a, b), -Infinity) - along.reduce((a, b) => Math.min(a, b), Infinity);
  });
  return { long: Math.max(...widths), slim: Math.min(...widths) };
}

for (const detail of ["full", "light"] as const)
  test(`the hook of the ${detail} site carries the bucket or the bars, never both`, () => {
    const site = makeJobsite({ detail, crew: false });
    const bucket = hanging(site, { hung: "bucket" });
    const bars = hanging(site, { hung: "rebar" });
    const again = hanging(site, { hung: "bucket" });
    console.log(detail, JSON.stringify({ bucket, bars }));
    expect(bucket.long).toBeLessThan(2.4);
    expect(bucket.slim).toBeGreaterThan(0.9 * LOAD.bucket.diameter);
    expect(again).toEqual(bucket);
    expect(bars.long).toBeGreaterThan(0.9 * LOAD.rebar.length);
    expect(bars.slim).toBeLessThan(0.4);
  }, 60_000);
