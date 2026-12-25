/**
 * Trees for a whole neighbourhood. The modelled trees are photographed from eight sides and four heights, and thousands of
 * them are then drawn as those pictures: each turns the one to the camera that it would show, takes the light of the scene
 * as a round crown does, and throws the shadow of the picture that the sun sees. A second picture has how far each leaf
 * stands out towards the camera, so that the parts of a crown shade one another as those of the model do.
 */
import * as THREE from "three";
import { breathe } from "./slowly";
import { makeTree, prepareTrees, SPECIES, THROUGH, type Species } from "./trees";

/** One tree of a wood: where its foot is, how high it is and how far its crown reaches, m, and which picture book it is from. */
export interface Card {
  kind: number;
  x: number;
  y: number;
  z: number;
  height: number;
  crown: number;
  yaw: number;
}
/** The colour that a tree of a wood has over its kind's: they differ in depth of green first and in warmth second, as `makeForest` has them. */
export function tintOf(i: number, out: THREE.Color): THREE.Color {
  const [deep, warm] = [0.84 + 0.28 * ((i * 0.618034) % 1), (((i * 0.754878) % 1) - 0.5) * 0.16];
  return out.setRGB(deep * (1 + warm), deep, deep * (1 - warm));
}
export interface Book {
  readonly picture: THREE.Texture;
  /** Height and crown of each kind's own model, m. */
  readonly sizes: readonly { height: number; crown: number }[];
  /** One mesh with all these trees, in metres. `rise` is the share of their height that they have, all of it if left out. */
  plant(trees: Card[], rise?: THREE.IUniform<number>): THREE.Mesh;
  /** Leaves a tree of such a mesh out, or puts it back. */
  hide(wood: THREE.Mesh, i: number, hidden: boolean): void;
  /** Draws the pictures again, which are gone when the browser has taken the graphics card away. */
  draw(): Promise<void>;
  dispose(): void;
}

const SIDES = 8;
/** Degrees above the horizon that the pictures are taken from. */
const RISES = [6, 30, 56, 85];
/** Books beside each other in the picture of them all. */
const ACROSS = 2;
/** The pictures are this much brighter than the trees are, or eight bits would not hold the dark of the leaves. */
const BRIGHT = 4;
const deg = Math.PI / 180;
/** Where three.js adds a light. */
const DIRECT = "RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );";

/** `ready` is asked before each picture is drawn, and has the graphics card prepared for it without holding up a running scene. */
export async function pictureBook(
  renderer: THREE.WebGLRenderer,
  kinds: { species: Species; seed: number }[],
  tile: number,
  ready: (scene: THREE.Scene, eye: THREE.Camera, target: THREE.WebGLRenderTarget) => Promise<void>,
): Promise<Book> {
  /** On a phone the pictures are half as large, and leaves are looked for in two places on the way to the sun and not in three. */
  const steps = tile < 100 ? 2 : 3;
  await Promise.all(kinds.map(({ species, seed }) => prepareTrees([species], { variants: 1, seed, lod: "mid" })));
  const down = Math.ceil(kinds.length / ACROSS);
  const target = new THREE.WebGLRenderTarget(tile * SIDES * ACROSS, tile * RISES.length * down, {
    samples: 4,
    generateMipmaps: true,
    minFilter: THREE.LinearMipmapLinearFilter,
    anisotropy: 4,
  });
  const relief = new THREE.WebGLRenderTarget(target.width, target.height, {
    samples: 4,
    format: THREE.RedFormat,
    generateMipmaps: true,
    minFilter: THREE.LinearMipmapLinearFilter,
  });
  /** The same tree in greys: white is `half` nearer than its stem, and black as much farther off. */
  const greys = new Map<THREE.Material, THREE.MeshDepthMaterial>();
  const grey = (own: THREE.Material) => {
    let m = greys.get(own);
    if (!m) {
      greys.set(own, (m = (own as THREE.MeshDepthMaterial).clone()));
      m.depthPacking = THREE.BasicDepthPacking;
      m.onBeforeCompile = own.onBeforeCompile;
      m.customProgramCacheKey = () => `${own.customProgramCacheKey()}-grey`;
    }
    return m;
  };
  const light = new THREE.AmbientLight("#fff", BRIGHT * Math.PI);
  /** Of each kind: half the side of its pictures, the height of their middle, and the tree's own height and crown. */
  const about: { half: number; middle: number; height: number; crown: number }[] = [];
  const paint = async (k: number, { species, seed }: (typeof kinds)[number]) => {
    await breathe();
    const tree = makeTree(species, { seed, lod: "mid" });
    const box = new THREE.Box3();
    /** What each part is drawn with in a shadow. */
    const flat = new Map<unknown, THREE.Material>();
    tree.group.traverse((o) => {
      if (o instanceof THREE.Mesh) flat.set(o.material, o.customDepthMaterial!);
      if (o instanceof THREE.InstancedMesh && o.visible) box.union(new THREE.Box3().setFromBufferAttribute(o.geometry.getAttribute("position") as THREE.BufferAttribute).applyMatrix4(new THREE.Matrix4().fromArray(o.instanceMatrix.array)));
    });
    const height = box.max.y;
    const crown = Math.max(-box.min.x, box.max.x, -box.min.z, box.max.z);
    // A margin round each, so that the smaller copies of the picture don't mix neighbours.
    const half = Math.hypot(height / 2, crown) * 1.07;
    about[k] = { half, middle: height / 2, height, crown };

    // The light comes evenly from everywhere, so turning the tree is as good as walking round it.
    const scene = new THREE.Scene().add(light);
    for (const [e, rise] of RISES.entries()) {
      for (let a = 0; a < SIDES; a++) {
        const one = tree.group.clone();
        one.position.y = -height / 2;
        const turned = new THREE.Group().add(one);
        turned.rotation.set(rise * deg, (-a / SIDES) * 2 * Math.PI, 0, "XYZ");
        turned.position.set((2 * a + 1) * half, (2 * e + 1) * half, 0);
        scene.add(turned);
      }
    }
    const [x, y] = [(k % ACROSS) * SIDES * tile, Math.floor(k / ACROSS) * RISES.length * tile];
    for (const to of [target, relief]) {
      const camera = new THREE.OrthographicCamera(0, 2 * half * SIDES, 2 * half * RISES.length, 0, half, half * 3);
      camera.position.z = half * 2;
      to.scissorTest = true;
      to.viewport.set(x, y, SIDES * tile, RISES.length * tile);
      to.scissor.copy(to.viewport);
      await ready(scene, camera, to);
      const was = { target: renderer.getRenderTarget(), alpha: renderer.getClearAlpha(), color: renderer.getClearColor(new THREE.Color()), auto: renderer.autoClear };
      renderer.setClearColor("#000", 0);
      renderer.autoClear = true;
      renderer.setRenderTarget(to);
      renderer.clear();
      renderer.render(scene, camera);
      renderer.setRenderTarget(was.target);
      renderer.setClearColor(was.color, was.alpha);
      renderer.autoClear = was.auto;
      scene.traverse((o) => {
        const own = o instanceof THREE.Mesh && flat.get(o.material);
        if (own) o.material = grey(own);
      });
    }
    tree.dispose();
  };
  const draw = async () => {
    for (const [k, kind] of kinds.entries()) await paint(k, kind);
    for (const m of greys.values()) m.dispose();
    greys.clear();
  };
  await draw();

  const uniforms = {
    uBook: { value: target.texture },
    uRelief: { value: relief.texture },
    /** The light that comes through its leaves, and 1 where needles stand so close that they shade one another at once. */
    uLeaf: { value: kinds.map(({ species }) => new THREE.Vector4(...new THREE.Color(SPECIES[species].through).toArray(), SPECIES[species].conifer ? 1 : 0)) },
    uAbout: { value: about.map((a) => new THREE.Vector4(a.half, a.middle, a.height, a.crown)) },
  };
  const HEAD = `
attribute vec4 aPlace; attribute vec4 aSize; attribute vec3 aTint;
uniform vec4 uAbout[${kinds.length}]; uniform vec4 uLeaf[${kinds.length}]; uniform float uRise;
varying vec2 vCorner; varying vec3 vTint; varying vec4 vThrough; varying vec3 vRight, vUp, vBack;
flat varying vec4 vSides; flat varying vec3 vBook;`;
  // In the shadow's picture the camera is the sun, which stands equally far from everything.
  const BODY = `
vec4 about = uAbout[int(aSize.z + 0.5)];
float wide = aSize.x / about.w, tall = aSize.y / about.z * uRise;
vec3 middle = aPlace.xyz + vec3(0.0, about.y * tall, 0.0);
vec3 inWorld = (modelMatrix * vec4(middle, 1.0)).xyz;
vec3 back = vec3(viewMatrix[0][2], viewMatrix[1][2], viewMatrix[2][2]);
if (projectionMatrix[2][3] != 0.0) back = normalize(-(transpose(mat3(viewMatrix)) * viewMatrix[3].xyz) - inWorld);
vec2 flatly = back.xz + 1e-4 * vec2(viewMatrix[0][2], viewMatrix[2][2]) + 1e-6;
vec3 right = normalize(vec3(flatly.y, 0.0, -flatly.x));
vec3 up = cross(back, right);
float rise = degrees(asin(clamp(back.y, -1.0, 1.0)));
float e = rise < ${RISES[1]!.toFixed(1)} ? (rise - ${RISES[0]!.toFixed(1)}) / ${(RISES[1]! - RISES[0]!).toFixed(1)}
  : rise < ${RISES[2]!.toFixed(1)} ? 1.0 + (rise - ${RISES[1]!.toFixed(1)}) / ${(RISES[2]! - RISES[1]!).toFixed(1)}
  : 2.0 + (rise - ${RISES[2]!.toFixed(1)}) / ${(RISES[3]! - RISES[2]!).toFixed(1)};
e = clamp(e, 0.0, ${(RISES.length - 1).toFixed(1)});
float a = mod((atan(back.x, back.z) - aPlace.w) / ${(2 * Math.PI).toFixed(7)} * ${SIDES.toFixed(1)}, ${SIDES.toFixed(1)});
// Between two pictures one quickly takes over from the other: half of each would be a blur.
vSides = vec4(floor(a), mod(floor(a) + 1.0, ${SIDES.toFixed(1)}), floor(min(e, ${(RISES.length - 1.001).toFixed(3)})), smoothstep(0.35, 0.65, fract(a)));
vBook = vec3(mod(aSize.z, ${ACROSS.toFixed(1)}) * ${SIDES.toFixed(1)}, floor(aSize.z / ${ACROSS.toFixed(1)}) * ${RISES.length.toFixed(1)}, smoothstep(0.3, 0.7, e - vSides.z));
vCorner = position.xy; vTint = aTint; vThrough = uLeaf[int(aSize.z + 0.5)]; vRight = right; vUp = up; vBack = back;
float lean = sqrt(max(0.0, 1.0 - back.y * back.y));
vec3 transformed = middle + (right * position.x * wide + up * position.y * length(vec2(tall * lean, wide * back.y))) * about.x * (1.0 - aSize.w);`;
  const LOOKUP = `
uniform sampler2D uBook, uRelief;
varying vec2 vCorner; varying vec3 vTint; varying vec4 vThrough; varying vec3 vRight, vUp, vBack;
flat varying vec4 vSides; flat varying vec3 vBook;
const vec2 pages = vec2(${(SIDES * ACROSS).toFixed(1)}, ${(RISES.length * down).toFixed(1)});
vec2 dx, dy;
vec4 page(float side, float rise) { return textureGrad(uBook, (vBook.xy + vec2(side, rise) + vCorner * 0.5 + 0.5) / pages, dx, dy); }
vec4 row(float rise) {
  if (vSides.w <= 0.0) return page(vSides.x, rise);
  if (vSides.w >= 1.0) return page(vSides.y, rise);
  return mix(page(vSides.x, rise), page(vSides.y, rise), vSides.w);
}
// Most cards show one picture and not a mixture of four, and then no other is looked at.
vec4 seen() {
  dx = dFdx(vCorner) * 0.5 / pages; dy = dFdy(vCorner) * 0.5 / pages;
  if (vBook.z <= 0.0) return row(vSides.z);
  if (vBook.z >= 1.0) return row(vSides.z + 1.0);
  return mix(row(vSides.z), row(vSides.z + 1.0), vBook.z);
}`;
  const SHADE = `
// How far the crown stands out towards the camera at a place of the card, in half its sides, -1 to 1.
float stands(vec2 at) {
  vec2 own = vBook.xy + vec2(vSides.w < 0.5 ? vSides.x : vSides.y, vSides.z + step(0.5, vBook.z));
  return textureGrad(uRelief, (own + clamp(at * 0.5 + 0.5, 0.01, 0.99)) / pages, dx, dy).r * 2.0 - 1.0;
}
// The share of the sun that gets to a leaf past those between them. \`way\` is where the sun is, in the frame of the card.
float sunlit(vec3 dir) {
  vec3 world = dir * mat3(viewMatrix), way = vec3(dot(world, vRight), dot(world, vUp), dot(world, vBack));
  float from = stands(vCorner), hidden = 0.0;
  for (int i = 0; i < ${steps}; i++) {
    float t = ${steps === 2 ? "i == 0 ? 0.10 : 0.30" : "i == 0 ? 0.06 : i == 1 ? 0.16 : 0.36"};
    hidden = max(hidden, smoothstep(0.03, vThrough.a > 0.5 ? 0.07 : 0.24, stands(vCorner + way.xy * t) - from - way.z * t));
  }
  // From behind it comes through the thin top and sides, which a picture of the front knows nothing of.
  return 1.0 - mix(0.5, 0.9, smoothstep(-0.5, 0.2, way.z)) * hidden;
}
// The sheen on the leaves. They point every way, so that it is spread over all of the crown.
vec3 sheen(vec3 light, vec3 dir, vec3 n, vec3 view) {
  vec3 h = normalize(dir + view);
  float a = 0.5, facing = max(dot(n, dir), 0.0), q = pow2(max(dot(n, h), 0.0)) * (a - 1.0) + 1.0;
  float strong = mix(0.018, 0.35, pow(1.0 - max(dot(view, h), 0.0), 5.0));
  return light * strong * a / (PI * q * q) * 0.25 * facing / max(mix(facing, max(dot(n, view), 0.0), 0.5), 0.1);
}`;
  const cards = <T extends THREE.Material>(m: T, name: string, rise: THREE.IUniform<number>, fragment: (s: string) => string) => {
    m.customProgramCacheKey = () => `tree-cards-${name}-${kinds.length}-${steps}`;
    m.onBeforeCompile = (s) => {
      Object.assign(s.uniforms, uniforms, { uRise: rise });
      s.vertexShader = s.vertexShader.replace("#include <common>", `#include <common>\n${HEAD}`).replace("#include <begin_vertex>", BODY);
      s.fragmentShader = fragment(s.fragmentShader.replace("#include <common>", `#include <common>\n${LOOKUP}`));
    };
    return m;
  };
  const paints = (rise: THREE.IUniform<number>) => {
    const lit = cards(new THREE.MeshLambertMaterial({ alphaTest: 0.42 }), "lit", rise, (f) =>
      f
        .replace("#include <map_fragment>", `vec4 leaf = seen();\ndiffuseColor = vec4(leaf.rgb / max(leaf.a, 0.05) * vTint / ${BRIGHT.toFixed(1)}, leaf.a);`)
        .replace("#include <lights_lambert_pars_fragment>", `#include <lights_lambert_pars_fragment>\n${THROUGH}\n${SHADE}`)
        .replace(
          "#include <lights_fragment_begin>",
          THREE.ShaderChunk.lights_fragment_begin.replaceAll(
            DIRECT,
            `directLight.color *= sunlit(directLight.direction);
${DIRECT}
reflectedLight.directDiffuse += leafThrough(directLight.color, directLight.direction, geometryNormal, geometryViewDir, diffuseColor.rgb * vThrough.rgb) + (1.0 - 0.75 * vThrough.a) * sheen(directLight.color, directLight.direction, geometryNormal, geometryViewDir);`,
          ),
        )
        // The light falls on a round crown, and mostly from above, since leaves lie level.
        .replace(
          "#include <normal_fragment_begin>",
          `float across = dot(vCorner, vCorner) * 1.25;
  vec3 round = vRight * vCorner.x * 1.12 + vUp * vCorner.y * 1.12 + vBack * sqrt(max(0.04, 1.0 - across));
  vec3 normal = normalize(mat3(viewMatrix) * normalize(round + vec3(0.0, 0.45, 0.0)));
  vec3 nonPerturbedNormal = normal;`,
        ),
    );
    const depth = cards(new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking, alphaTest: 0.42 }), "depth", rise, (f) => f.replace("#include <map_fragment>", "diffuseColor.a = seen().a;"));
    return { lit, depth };
  };
  const grown = paints({ value: 1 });

  const quad = new THREE.PlaneGeometry(2, 2);
  const made = new Set<THREE.InstancedBufferGeometry>();
  return {
    picture: target.texture,
    sizes: about,
    draw,
    hide(wood, i, hidden) {
      const a = wood.geometry.getAttribute("aSize") as THREE.InstancedBufferAttribute;
      a.setW(i, hidden ? 1 : 0);
      a.addUpdateRange(i * 4, 4);
      a.needsUpdate = true;
    },
    plant(trees, rise) {
      const { lit, depth } = rise ? paints(rise) : grown;
      const g = new THREE.InstancedBufferGeometry();
      g.index = quad.index;
      g.setAttribute("position", quad.getAttribute("position"));
      g.setAttribute("normal", quad.getAttribute("normal"));
      const tone = new THREE.Color();
      const [place, size, tint] = [new Float32Array(trees.length * 4), new Float32Array(trees.length * 4), new Float32Array(trees.length * 3)];
      trees.forEach((t, i) => {
        place.set([t.x, t.y, t.z, t.yaw], i * 4);
        size.set([t.crown, t.height, t.kind, 0], i * 4);
        tintOf(i, tone).toArray(tint, i * 3);
      });
      g.setAttribute("aPlace", new THREE.InstancedBufferAttribute(place, 4));
      g.setAttribute("aSize", new THREE.InstancedBufferAttribute(size, 4));
      g.setAttribute("aTint", new THREE.InstancedBufferAttribute(tint, 3));
      g.instanceCount = trees.length;
      made.add(g);
      g.addEventListener("dispose", () => made.delete(g));
      const mesh = new THREE.Mesh(g, lit);
      mesh.name = "tree cards";
      mesh.customDepthMaterial = depth;
      mesh.frustumCulled = false;
      mesh.castShadow = true;
      return mesh;
    },
    dispose() {
      for (const g of made) g.dispose();
      for (const o of [target, relief, grown.lit, grown.depth, quad]) o.dispose();
    },
  };
}
