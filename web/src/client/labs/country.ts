/**
 * The country as a field of small posts, one for every 20 km, as tall as the land. Each cement plant stands on it as a
 * column: the solid part is the clinker the records prove it made, and the glass above is what they still allow.
 */
import * as THREE from "three";
import { bytes, points, records } from "../../records";
import { beam, clamp, type Lab, type Look, melt, mix, type Pin, room, V } from "./stage";

/** Ten kilometers to a unit. */
const S = 0.1;
const [NEAR, FAR, WIDE] = [190, 290, 1.45];
const SOLID = new THREE.Color(0x38e0c4);
const CLASH = new THREE.Color(0xff3d22);
/** Units of height to a thousand tonnes. */
const TALL = 0.0165;

export default async function (stage: HTMLElement, choose: (values: Record<string, unknown>) => void): Promise<Lab> {
  const c = await records.load("country");
  const r = room(stage, { fov: 28, sway: 3, rise: [22, 80], offset: (narrow) => (narrow ? [0, 0.02] : [0.004, 0.045]), exposure: 1.15 });
  const [cx, cy] = [(c.west + c.east) / 2, (c.south + c.north) / 2];
  const X = (x: number) => (x - cx) * S;
  const Z = (y: number) => (cy - y) * S;
  const [land, zone] = [bytes(c.land), bytes(c.zone)];
  const [dx, dy] = [(c.east - c.west) / c.cols, (c.north - c.south) / c.rows];
  const rise = (b: number) => 0.8 + Math.max(0, b - 1) * 0.085;
  const heightAt = (x: number, y: number) => {
    const [i, q] = [clamp(Math.floor((x - c.west) / dx), 0, c.cols - 1), clamp(Math.floor((c.north - y) / dy), 0, c.rows - 1)];
    return rise(land[q * c.cols + i]! || 1);
  };

  /* ---------- Land ---------- */
  const cells: number[] = [];
  for (let i = 0; i < land.length; i++) if (land[i]) cells.push(i);
  const post = new THREE.BoxGeometry(dx * S * 0.8, 1, dy * S * 0.8).translate(0, 0.5, 0);
  const posts = new THREE.InstancedMesh(post, melt(new THREE.MeshStandardMaterial({ color: 0xffffff, roughness: 0.85 }), NEAR, FAR, WIDE), cells.length);
  const m = new THREE.Matrix4();
  const base = cells.map((i) => {
    const high = clamp((land[i]! - 1) / 190);
    return new THREE.Color(0x2b333d).lerp(new THREE.Color(0xc3ccd6), high ** 0.75);
  });
  cells.forEach((i, k) => {
    const [q, col] = [Math.floor(i / c.cols), i % c.cols];
    m.makeScale(1, rise(land[i]!), 1).setPosition(X(c.west + (col + 0.5) * dx), 0, Z(c.north - (q + 0.5) * dy));
    posts.setMatrixAt(k, m);
    posts.setColorAt(k, base[k]!);
  });
  posts.frustumCulled = false;
  r.scene.add(posts);
  r.scene.add(new THREE.HemisphereLight(0xc8dcf0, 0x0c0f12, 0.9));
  const sun = new THREE.DirectionalLight(0xfff0da, 3);
  sun.position.set(-240, 150, -120);
  r.scene.add(sun);

  /* ---------- The sea, as a chart draws it ---------- */
  const drops: number[] = [];
  for (let x = -430; x <= 430; x += 5)
    for (let z = -270; z <= 270; z += 5) {
      const [i, q] = [Math.floor((x / S + cx - c.west) / dx), Math.floor((c.north - (cy - z / S)) / dy)];
      if (i >= 0 && i < c.cols && q >= 0 && q < c.rows && land[q * c.cols + i]) continue;
      drops.push(x, 0, z);
    }
  const sea = new THREE.BufferGeometry();
  sea.setAttribute("position", new THREE.Float32BufferAttribute(drops, 3));
  r.scene.add(new THREE.Points(sea, melt(new THREE.PointsMaterial({ color: 0x4d7f99, size: 1.1, transparent: true, opacity: 0.55 }), 120, 285, 1.5)));

  /* ---------- State lines ---------- */
  const border = (test: (g: number) => boolean) => {
    const at: number[] = [];
    for (const [g, ...flat] of c.states) {
      if (!test(g!)) continue;
      const v = points(flat);
      for (let i = 1; i < v.length; i++) {
        const [a, b] = [v[i - 1]!, v[i]!];
        const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / 30));
        for (let k = 0; k < n; k++)
          for (const t of [k / n, (k + 1) / n]) {
            const [x, y] = [mix(a[0], b[0], t), mix(a[1], b[1], t)];
            at.push(X(x), heightAt(x, y) + 0.7, Z(y));
          }
      }
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    return g;
  };
  r.scene.add(new THREE.LineSegments(border(() => true), melt(new THREE.LineBasicMaterial({ color: 0xaebccc, transparent: true, opacity: 0.2 }), NEAR, FAR, WIDE)));
  const outline = new THREE.LineSegments(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({ color: SOLID, transparent: true, opacity: 0.95, depthTest: false }));
  outline.frustumCulled = false;
  r.scene.add(outline);

  /* ---------- Plants ---------- */
  const n = c.plants.length;
  const feet = c.plants.map((p) => V(X(p[2]), heightAt(p[2], p[3]), Z(p[3])));
  // Plants in one town would stand inside one another, so each steps aside from the ones before it.
  feet.forEach((f, i) => {
    for (let tries = 0; tries < 24; tries++) {
      const near = feet.slice(0, i).find((g) => Math.hypot(g.x - f.x, g.z - f.z) < 5.4);
      if (!near) break;
      const a = tries * 2.4 + i;
      f.set(f.x + Math.cos(a) * 2.4, f.y, f.z + Math.sin(a) * 2.4);
    }
  });
  const pillar = new THREE.CylinderGeometry(2.3, 2.3, 1, 24).translate(0, 0.5, 0);
  const solid = new THREE.InstancedMesh(pillar, new THREE.MeshStandardMaterial({ color: 0xffffff, roughness: 0.4, emissive: 0x0b4a42, emissiveIntensity: 1 }), n);
  const glass = new THREE.InstancedMesh(pillar, new THREE.MeshStandardMaterial({ color: 0xffffff, transparent: true, opacity: 0.32, roughness: 0.2, depthWrite: false }), n);
  const rims = new THREE.InstancedMesh(new THREE.TorusGeometry(2.3, 0.16, 6, 32).rotateX(Math.PI / 2), new THREE.MeshBasicMaterial({ color: 0xffffff }), n);
  const alarm = new THREE.InstancedMesh(
    new THREE.CylinderGeometry(1.7, 1.7, 1, 12, 1, true).translate(0, 0.5, 0),
    new THREE.MeshBasicMaterial({ map: beam(), color: 0xff4a2a, transparent: true, opacity: 0.7, blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide }),
    n,
  );
  for (const mesh of [solid, glass, rims, alarm]) {
    mesh.frustumCulled = false;
    r.scene.add(mesh);
  }
  const low = new Float32Array(n);
  const high = new Float32Array(n);
  /** How brightly each plant stands out, and how badly its district clashes. */
  const lit = new Float32Array(n);
  const bad = new Float32Array(n);
  const glowing = new Float32Array(c.districts.length);
  const wrong = new Float32Array(c.districts.length);
  const tint = new THREE.Color();
  const DIM = new THREE.Color(0x9fb0be);
  const paint = () => {
    for (let k = 0; k < n; k++) {
      const f = feet[k]!;
      const put = (mesh: THREE.InstancedMesh, y: number, h: number, w = 1) => mesh.setMatrixAt(k, m.makeScale(w, Math.max(0.001, h), w).setPosition(f.x, y, f.z));
      put(solid, f.y, low[k]!);
      put(glass, f.y + low[k]!, Math.max(0, high[k]! - low[k]!));
      put(rims, f.y + high[k]!, 1);
      put(alarm, f.y, bad[k]! * 46);
      tint.copy(DIM).lerp(SOLID, lit[k]!).lerp(CLASH, bad[k]!);
      for (const mesh of [solid, glass, rims]) mesh.setColorAt(k, tint);
    }
    for (const mesh of [solid, glass, rims, alarm]) mesh.instanceMatrix.needsUpdate = true;
    for (const mesh of [solid, glass, rims]) mesh.instanceColor!.needsUpdate = true;
    cells.forEach((i, k) => {
      const d = zone[i]! - 1;
      if (d < 0) return;
      tint.copy(base[k]!).lerp(SOLID, glowing[d]! * 0.34).lerp(CLASH, wrong[d]! * 0.42);
      posts.setColorAt(k, tint);
    });
    posts.instanceColor!.needsUpdate = true;
  };

  /* ---------- What the engine said ---------- */
  let scene: { district: number; plants: [number, number][]; clash: number[] } | undefined;
  let hovered = -1;
  const mt = (v: number) => (v / 1000).toFixed(2);
  const label = (k: number, cls = ""): Pin => {
    const [city, state, , , , d] = c.plants[k]!;
    const [a, b] = scene!.plants[k]!;
    const clash = scene!.clash.includes(d);
    return { at: V(feet[k]!.x, feet[k]!.y + high[k]! + 1, feet[k]!.z), html: `<b>${city}, ${state}</b><i>${clash ? "can’t add up" : `${mt(a)}–${mt(b)} Mt`}</i>`, cls: `${clash ? "no" : "go"} ${cls}` };
  };
  const pins = () => {
    if (!scene) return;
    const { clash, district } = scene;
    // Where the records clash, one label speaks for the district. It stands at its biggest plant.
    const first = (d: number) => c.plants.findIndex((p) => p[5] === d);
    const list = c.plants.flatMap((p, k) => (p[5] === district && !clash.includes(district) ? [k] : [])).slice(0, r.narrow() ? 2 : 4);
    if (hovered >= 0 && !list.includes(hovered)) list.unshift(hovered);
    r.pins([
      ...list.map((k) => label(k, k === hovered ? "at" : "")),
      ...clash.slice(0, 4).map((d): Pin => ({ at: V(feet[first(d)]!.x, feet[first(d)]!.y + 34, feet[first(d)]!.z), html: `<b>${c.districts[d]![0].replace(/,.*/, "")}</b><i>the records disagree</i>`, cls: "no" })),
    ]);
  };
  const view = (d: number, jump = false): Look => {
    const mine = c.plants.flatMap((p, k) => (p[5] === d ? [feet[k]!] : []));
    const box = new THREE.Box3().setFromPoints(mine);
    const mid = box.getCenter(V(0, 0, 0));
    const wide = Math.max(box.max.x - box.min.x, (box.max.z - box.min.z) * 1.2);
    // The first look takes in the whole country.
    if (jump) return { at: r.narrow() ? V(30, 0, 14) : V(0, 0, 10), distance: r.narrow() ? 760 : 372, turn: 3, rise: 50 };
    return { at: V(mid.x, 8, mid.z), distance: Math.max(r.narrow() ? 260 : 215, wide * (r.narrow() ? 4.6 : 3.1)), turn: clamp(-mid.x / 14, -18, 18), rise: 36 };
  };
  r.pick(
    () => feet.map((f, k) => V(f.x, f.y + high[k]! / 2, f.z)),
    34,
    (k) => choose({ district: c.plants[k]![5] }),
    (k) => {
      hovered = k;
      pins();
    },
  );
  r.go(view(0, true), true);
  paint();
  await r.start();

  return {
    update(next) {
      const first = !scene;
      const moved = !first && scene!.district !== next.district;
      scene = next;
      const was = [low, high, lit, bad, glowing, wrong].map((a) => a.slice());
      if (first || moved) {
        outline.geometry.dispose();
        outline.geometry = border((g) => g === next.district);
      }
      (outline.material as THREE.LineBasicMaterial).color.copy(next.clash.includes(next.district) ? CLASH : SOLID);
      r.move("bounds", first ? 1300 : 480, (t) => {
        const k3 = 1 - (1 - t) ** 3;
        c.plants.forEach((p, k) => {
          const mine = p[5] === next.district;
          low[k] = mix(was[0]![k]!, next.plants[k]![0] * TALL, k3);
          high[k] = mix(was[1]![k]!, next.plants[k]![1] * TALL, k3);
          lit[k] = mix(was[2]![k]!, mine ? 1 : 0.28, k3);
          bad[k] = mix(was[3]![k]!, next.clash.includes(p[5]) ? 1 : 0, k3);
        });
        c.districts.forEach((_, d) => {
          glowing[d] = mix(was[4]![d]!, d === next.district && !next.clash.includes(d) ? 1 : 0, k3);
          wrong[d] = mix(was[5]![d]!, next.clash.includes(d) ? 1 : 0, k3);
        });
        paint();
        if (t === 1) pins();
      });
      if (moved) r.go(view(next.district));
    },
  };
}
