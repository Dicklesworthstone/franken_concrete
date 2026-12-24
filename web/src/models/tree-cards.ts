/**
 * Trees for a whole neighbourhood. The modelled trees are photographed from eight sides and four heights, and thousands of
 * them are then drawn as those pictures: each turns the one to the camera that it would show, takes the light of the scene
 * as a round crown does, and throws the shadow of the picture that the sun sees.
 */
import * as THREE from "three";
import { makeTree, prepareTrees, type Species } from "./trees";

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

export async function pictureBook(renderer: THREE.WebGLRenderer, kinds: { species: Species; seed: number }[], tile: number, pause: () => Promise<void>): Promise<Book> {
  await Promise.all(kinds.map(({ species, seed }) => prepareTrees([species], { variants: 1, seed, lod: "mid" })));
  const down = Math.ceil(kinds.length / ACROSS);
  const target = new THREE.WebGLRenderTarget(tile * SIDES * ACROSS, tile * RISES.length * down, {
    samples: 4,
    generateMipmaps: true,
    minFilter: THREE.LinearMipmapLinearFilter,
    anisotropy: 4,
  });
  target.scissorTest = true;
  const light = new THREE.AmbientLight("#fff", BRIGHT * Math.PI);
  /** Of each kind: half the side of its pictures, the height of their middle, and the tree's own height and crown. */
  const about: { half: number; middle: number; height: number; crown: number }[] = [];
  for (const [k, { species, seed }] of kinds.entries()) {
    await pause();
    const tree = makeTree(species, { seed, lod: "mid" });
    const box = new THREE.Box3();
    tree.group.traverse((o) => {
      if (o instanceof THREE.InstancedMesh && o.visible) box.union(new THREE.Box3().setFromBufferAttribute(o.geometry.getAttribute("position") as THREE.BufferAttribute).applyMatrix4(new THREE.Matrix4().fromArray(o.instanceMatrix.array)));
    });
    const height = box.max.y;
    const crown = Math.max(-box.min.x, box.max.x, -box.min.z, box.max.z);
    // A margin round each, so that the smaller copies of the picture don't mix neighbours.
    const half = Math.hypot(height / 2, crown) * 1.07;
    about.push({ half, middle: height / 2, height, crown });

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
    const camera = new THREE.OrthographicCamera(0, 2 * half * SIDES, 2 * half * RISES.length, 0, 1, half * 1000);
    camera.position.z = half * 500;
    const [x, y] = [(k % ACROSS) * SIDES * tile, Math.floor(k / ACROSS) * RISES.length * tile];
    target.viewport.set(x, y, SIDES * tile, RISES.length * tile);
    target.scissor.copy(target.viewport);
    const was = { target: renderer.getRenderTarget(), alpha: renderer.getClearAlpha(), color: renderer.getClearColor(new THREE.Color()), auto: renderer.autoClear };
    // Edges fade into the green of leaves in the shade.
    renderer.setClearColor(new THREE.Color(0.1, 0.13, 0.055), 0);
    renderer.autoClear = true;
    renderer.setRenderTarget(target);
    renderer.clear();
    renderer.render(scene, camera);
    renderer.setRenderTarget(was.target);
    renderer.setClearColor(was.color, was.alpha);
    renderer.autoClear = was.auto;
    tree.dispose();
  }

  const uniforms = {
    uBook: { value: target.texture },
    uAbout: { value: about.map((a) => new THREE.Vector4(a.half, a.middle, a.height, a.crown)) },
  };
  const HEAD = `
attribute vec4 aPlace; attribute vec4 aSize; attribute vec3 aTint;
uniform vec4 uAbout[${kinds.length}]; uniform float uRise;
varying vec2 vCorner; varying vec3 vTint; varying vec3 vRight, vUp, vBack;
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
vCorner = position.xy; vTint = aTint; vRight = right; vUp = up; vBack = back;
float lean = sqrt(max(0.0, 1.0 - back.y * back.y));
vec3 transformed = middle + (right * position.x * wide + up * position.y * length(vec2(tall * lean, wide * back.y))) * about.x * (1.0 - aSize.w);`;
  const LOOKUP = `
uniform sampler2D uBook;
varying vec2 vCorner; varying vec3 vTint; varying vec3 vRight, vUp, vBack;
flat varying vec4 vSides; flat varying vec3 vBook;
vec4 page(float side, float rise) { return texture2D(uBook, (vBook.xy + vec2(side, rise) + vCorner * 0.5 + 0.5) / vec2(${(SIDES * ACROSS).toFixed(1)}, ${(RISES.length * down).toFixed(1)})); }
vec4 seen() { return mix(mix(page(vSides.x, vSides.z), page(vSides.y, vSides.z), vSides.w), mix(page(vSides.x, vSides.z + 1.0), page(vSides.y, vSides.z + 1.0), vSides.w), vBook.z); }`;
  const cards = <T extends THREE.Material>(m: T, name: string, rise: THREE.IUniform<number>, fragment: (s: string) => string) => {
    m.customProgramCacheKey = () => `tree-cards-${name}-${kinds.length}`;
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
        .replace("#include <map_fragment>", `vec4 leaf = seen();\ndiffuseColor = vec4(leaf.rgb * vTint / ${BRIGHT.toFixed(1)}, leaf.a);`)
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
      for (const o of [target, grown.lit, grown.depth, quad]) o.dispose();
    },
  };
}
