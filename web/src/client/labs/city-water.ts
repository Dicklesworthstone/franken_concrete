/** Pittsburgh's rivers at normal pool: silt-green water with a running swell, and in it the sky, the banks and the city. */
import { mirrors } from "../../models/culled";
import * as THREE from "three";
import { POOL } from "../../models/bridge";
import { noiseTexture } from "../../models/kit";

/** Things with this layer switched on are seen in the rivers. */
export const MIRRORED = 1;

const SWELL = /* glsl */ `
float swell(vec2 p) {
  return texture2D(uNoise, p * .011 + uFlow * vec2(.0021, .0013)).r * .8 + texture2D(uNoise, p * .047 - uFlow * vec2(.006, .0095)).g * .24 + texture2D(uNoise, p * .17 + uFlow * vec2(.013, -.021)).a * .07;
}`;
const RIPPLES = /* glsl */ `
{
  float far = length(vViewPosition);
  float e = clamp(length(fwidth(vMap.xz)), .25, 30.);
  float h = swell(vMap.xz);
  vec2 slope = vec2(h - swell(vMap.xz + vec2(e, 0.)), h - swell(vMap.xz + vec2(0., e))) / e;
  rSlope = clamp(slope, -.35, .35) * mix(.9, .25, smoothstep(150., 1800., far));
  normal = normalize(normalMatrix * vec3(rSlope.x, 1., rSlope.y));
}`;
const IMAGE = /* glsl */ `
{
  // Ripples draw a reflection out up and down far more than to the sides.
  vec2 at = vSeen.xy / vSeen.w + rSlope * vec2(.03, .075);
  vec3 seen = vec3(0.);
  for (int k = -3; k < 4; k++) seen += texture2D(uImage, at + vec2(0., float(k) * .007)).rgb / 7.;
  float mirror = .03 + .97 * pow(1. - max(0., dot(normalize(vViewPosition), normal)), 4.);
  outgoingLight = mix(reflectedLight.directDiffuse + reflectedLight.indirectDiffuse, seen, mirror * .85) + reflectedLight.directSpecular * .25;
}`;

/** The camera of the mirror: the same view from as far under the water as the eye is over it. */
class Below extends THREE.PerspectiveCamera {
  private readonly flip = new THREE.Matrix4();
  private readonly down = new THREE.Matrix4().makeScale(1, -1, 1);
  private readonly plane = new THREE.Plane();
  private readonly clip = new THREE.Vector4();
  private readonly corner = new THREE.Vector4();
  constructor() {
    super();
    this.layers.set(MIRRORED);
    this.matrixAutoUpdate = this.matrixWorldAutoUpdate = false;
  }
  /** `into` turns a place in the world into one on the mirror's picture. */
  follow(eye: THREE.Camera, level: number, into: THREE.Matrix4) {
    this.flip.makeTranslation(0, 2 * level, 0).multiply(this.down);
    // Flipped once more about its own middle, so that what faces the eye still does.
    this.matrixWorld.multiplyMatrices(this.flip, eye.matrixWorld).multiply(this.down);
    this.matrixWorldInverse.copy(this.matrixWorld).invert();
    this.projectionMatrix.copy(eye.projectionMatrix);
    into.set(0.5, 0, 0, 0.5, 0, 0.5, 0, 0.5, 0, 0, 0.5, 0.5, 0, 0, 0, 1).multiply(this.projectionMatrix).multiply(this.matrixWorldInverse);
    // Nothing under the water counts, so its surface becomes the near plane (Lengyel 2005, "Oblique view frustum depth projection and clipping").
    const { plane, clip, corner } = this;
    plane.normal.set(0, 1, 0);
    plane.constant = -level;
    plane.applyMatrix4(this.matrixWorldInverse);
    clip.set(plane.normal.x, plane.normal.y, plane.normal.z, plane.constant);
    const p = this.projectionMatrix.elements;
    corner.set((Math.sign(clip.x) + p[8]!) / p[0]!, (Math.sign(clip.y) + p[9]!) / p[5]!, -1, (1 + p[10]!) / p[14]!);
    clip.multiplyScalar(2 / clip.dot(corner));
    p[2] = clip.x;
    p[6] = clip.y;
    p[10] = clip.z + 1;
    p[14] = clip.w;
    this.projectionMatrixInverse.copy(this.projectionMatrix).invert();
  }
}

/** `mirror` draws the scene once more, upside down, for its reflection. Without it the water shows the sky alone. */
export function rivers(box: { x: number; y: number; wide: number; tall: number }, mirror: boolean) {
  const flow = { value: 0 };
  const image = mirror ? new THREE.WebGLRenderTarget(1024, 576, { type: THREE.HalfFloatType, samples: 2 }) : undefined;
  const into = new THREE.Matrix4();
  const m = new THREE.MeshStandardMaterial({ color: mirror ? "#39443a" : "#27404f", roughness: mirror ? 0.11 : 0.2, metalness: 0, envMapIntensity: 1.15 });
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { uNoise: { value: noiseTexture() }, uFlow: flow, uImage: { value: image?.texture }, uInto: { value: into } });
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nvarying vec3 vMap;\nvarying vec4 vSeen;\nuniform mat4 uInto;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvMap = position;\nvSeen = uInto * modelMatrix * vec4(position, 1.);");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\nvarying vec3 vMap;\nvarying vec4 vSeen;\nuniform sampler2D uNoise, uImage;\nuniform float uFlow;\nuniform mat3 normalMatrix;\nvec2 rSlope;${SWELL}`)
      .replace("#include <normal_fragment_maps>", `#include <normal_fragment_maps>${RIPPLES}`)
      .replace("#include <color_fragment>", "#include <color_fragment>\ndiffuseColor.rgb *= .75 + .5 * texture2D(uNoise, vMap.xz * .0017 + uFlow * .0002).r;");
    if (image) s.fragmentShader = s.fragmentShader.replace("#include <opaque_fragment>", `${IMAGE}\n#include <opaque_fragment>`);
  };
  m.customProgramCacheKey = () => `city-river:${mirror}`;
  const mesh = new THREE.Mesh(new THREE.PlaneGeometry(box.wide, box.tall, 24, 20).rotateX(-Math.PI / 2).translate(box.x + box.wide / 2, POOL, -(box.y + box.tall / 2)), m);
  mesh.receiveShadow = true;
  mesh.name = "rivers";
  if (image) {
    const below = new Below();
    const level = new THREE.Vector3();
    const follow = (eye: THREE.Camera) => {
      below.follow(eye, level.set(0, POOL, 0).applyMatrix4(mesh.matrixWorld).y, into);
      return below;
    };
    mirrors.set(mesh, { target: image, eye: follow });
    mesh.onBeforeRender = (renderer, scene, eye) => {
      if (!(eye as THREE.PerspectiveCamera).isPerspectiveCamera) return;
      follow(eye);
      const was = renderer.getRenderTarget();
      const shadows = renderer.shadowMap.autoUpdate;
      renderer.shadowMap.autoUpdate = false;
      renderer.setRenderTarget(image);
      renderer.clear();
      renderer.render(scene, below);
      renderer.setRenderTarget(was);
      renderer.shadowMap.autoUpdate = shadows;
    };
  }
  return { mesh, flow };
}
