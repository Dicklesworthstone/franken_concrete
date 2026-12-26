/**
 * The fronts of the larger buildings, worked out from the place on the wall. There are four ways to build one:
 *
 *   holes     brick or stone with a window every few feet, each with its sill, its lintel and two sashes
 *   piers     stone or steel uprights from the street to the roof, and windows and dark panels set back between them
 *   ribbons   bands of glass from corner to corner, and precast concrete between them
 *   curtain   glass all over, in a grid of thin posts
 *
 * A window lies as deep in its wall as a real one. The line of sight goes on to the glass, the sun leaves its shadow in
 * the recess, and behind a lit pane it goes on again to the ceiling lamps and the back wall of a room. The street floor
 * has shops or a lobby. So far off that a window is smaller than a dot, all of it goes over into its mean. Meters.
 *
 * Where the buildings stand and how high they are is measured; their windows, trims and rooms are ours.
 */
import * as THREE from "three";
import { noiseTexture } from "../../models/kit";

export const KINDS = { holes: 0, piers: 1, ribbons: 2, curtain: 3 } as const;
export type Kind = keyof typeof KINDS;

export interface Lamps {
  /** Share of the windows with a light on. */
  value: number;
}
export const DICE = /* glsl */ `float dice(vec3 p) { return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453); }`;

const HEAD = /* glsl */ `
varying vec4 vWall;
varying vec3 vEnds, vPlace, vOut;
varying float vRoof;`;

const TOOLS = /* glsl */ `
uniform float uLit;
uniform sampler2D uNoise;
${DICE}
/** How much of a dot \`px\` wide lies between two edges. */
vec2 between(vec2 p, vec2 lo, vec2 hi, vec2 px) { return clamp((min(p + .5 * px, hi) - max(p - .5 * px, lo)) / px, 0., 1.); }
float inside(vec2 p, vec2 lo, vec2 hi, vec2 px) { vec2 a = between(p, lo, hi, px); return a.x * a.y; }
/** The same for a bar with its middle \`m\` away. */
float bar(float m, float half_, float px) { return clamp((min(m + .5 * px, half_) - max(m - .5 * px, -half_)) / px, 0., 1.); }
float gPane = 0., gOn = 0., gCoat = 0.;
vec3 gGlow = vec3(0.);
vec2 gTilt = vec2(0.);`;

/** `rooms` follows the line of sight into them; without it a lit window has one color. */
const FRONT = (rooms: boolean) => /* glsl */ `
if (vRoof > .5) {
  diffuseColor.rgb *= .72 + .5 * texture2D(uNoise, vWall.xy * .021).r + .16 * (texture2D(uNoise, vWall.yx * .17).r - .5);
} else {
  float seed = mod(floor(vWall.z), 1000.), kind = floor(vWall.z / 1000.);
  vec2 p = vWall.xy, px = max(fwidth(p), vec2(1e-3));
  float r1 = dice(vec3(seed, 1., 2.)), r2 = dice(vec3(seed, 5., 1.)), r3 = dice(vec3(seed, 8., 6.));
  float worn = texture2D(uNoise, p * vec2(.045, .02) + seed * .13).r, streak = texture2D(uNoise, p * vec2(.31, .011) + seed * .07).r;
  vec3 wall = diffuseColor.rgb * (.8 + .4 * worn) * (.88 + .24 * streak);
  vec3 N = normalize(vOut), T = vec3(N.z, 0., -N.x), ray = normalize(vPlace - cameraPosition);
  // Meters to the side for every meter into the wall.
  vec2 slope = vec2(dot(ray, T), ray.y) / max(-dot(ray, N), .04);
  vec3 trim = mix(wall, vec3(.5, .45, .37) * (.8 + .4 * worn), r3 > .4 ? .75 : .2);
  float top = vEnds.z - p.y;
  float foot = vWall.w > 9. ? 4.8 : 0.;
  bool street = foot > 0. && p.y < foot;

  /* ---------- One window and its bay ---------- */
  vec2 bay, lo, hi;
  float deep, posts = 1., rail = 0., from = foot;
  bool wide = kind > 1.5;
  if (street) {
    bay = vec2(5.4 + 1.6 * r1, foot);
    lo = vec2(.45, kind > 1.5 ? .12 : .55);
    hi = vec2(bay.x - .45, kind > .5 ? 4.1 : 3.3);
    deep = .35; posts = 3.; from = 0.; wide = false;
  } else if (kind < .5) {
    bay = vec2(2.5 + 1.3 * r1, 3.5 + .4 * r2);
    float w = r2 > .6 ? 1.75 : 1.15 + .25 * r3;
    lo = vec2(.5 * (bay.x - w), .85);
    hi = vec2(.5 * (bay.x + w), 2.75 + .2 * r1);
    deep = .26; posts = r2 > .6 ? 2. : 1.; rail = 1.;
  } else if (kind < 1.5) {
    bay = vec2(2.9 + 1.8 * r1, 3.75);
    lo = vec2(.42, .95);
    hi = vec2(bay.x - .42, 3.05);
    deep = .5; posts = floor((bay.x - .84) / 1.15 + .5);
  } else if (kind < 2.5) {
    bay = vec2(1.5 + .5 * r1, 3.8);
    lo = vec2(0., 1.); hi = vec2(bay.x, 2.85);
    deep = .22;
  } else {
    bay = vec2(1.45 + .35 * r1, 3.9);
    lo = vec2(0.); hi = bay;
    deep = .09;
    gCoat = .35 + .5 * r2;
  }
  vec2 q = vec2(p.x / bay.x + .5, (p.y - from) / bay.y), id = floor(q), c = (q - id) * bay;
  if (street) id.y = -1.;
  vec2 blur = px / bay;
  float far = smoothstep(.35, 1.1, max(blur.x, blur.y));
  // No corner and no roof cuts a window in two.
  float left = (id.x - .5) * bay.x, foot_ = from + max(id.y, 0.) * bay.y;
  float whole = step(foot_ + hi.y, vEnds.z - (wide ? .3 : .95)) * step(0., p.y);
  whole *= wide ? between(p, vec2(vEnds.x + .4), vec2(vEnds.y - .4), px).x : step(vEnds.x + .3, left + lo.x) * step(left + hi.x, vEnds.y - .3);
  vec2 a = vec2(wide ? -99. : lo.x, lo.y), b = vec2(wide ? 99. : hi.x, hi.y);
  if (kind > 2.5 && !street) { a.y = -99.; b.y = 99.; }

  /* ---------- The wall round it ---------- */
  vec3 face = wall;
  if (kind < 1.5) {
    // Stone under and over a window, a belt over the street floor, and a cornice with its shadow.
    if (kind < .5 && !street) face = mix(face, trim, max(inside(c, vec2(lo.x - .12, lo.y - .17), vec2(hi.x + .12, lo.y), px), inside(c, vec2(lo.x - .12, hi.y), vec2(hi.x + .12, hi.y + .27), px)) * whole * (1. - far));
    face = mix(face, trim, max(step(8., vWall.w) * bar(p.y - foot - .1, .22, px.y), step(48., vWall.w) * bar(top - 8.6, .25, px.y)));
    face = mix(face, trim * 1.06, clamp((1. - top) / px.y + .5, 0., 1.));
    face *= 1. - .45 * between(vec2(top), vec2(1.), vec2(1.9), px).y;
  } else {
    if (kind < 2.5) face *= 1. - .4 * bar(abs(mod(p.x, bay.x * 3.) - bay.x), .025, px.x) - .3 * bar(abs(c.y - .5), .02, px.y) * (1. - far);
    face = mix(face, vec3(.16, .165, .17), clamp((.45 - top) / px.y + .5, 0., 1.));
  }
  if (street) {
    // Signs and awnings over the shops, and stone up to the glass.
    vec3 sign = kind > .5 ? wall * .5 : mix(vec3(.07, .1, .09), vec3(.32, .09, .07), step(.6, dice(vec3(id.x, seed, 4.)))) + .12 * step(.8, dice(vec3(id.x, 2., seed)));
    face = mix(mix(face, trim, .6), sign, inside(c, vec2(.3, 3.4), vec2(bay.x - .3, 4.15), px) * whole * (1. - far));
  }

  /* ---------- Into the recess ---------- */
  vec2 s = c;
  vec3 near = face;
  if (kind > .5 && kind < 1.5 && !street) {
    // Between the piers a dark panel under each window, 20 cm back.
    s = c + slope * .2;
    vec3 panel = mix(vec3(.06, .065, .07), wall * .5, r3) * (.9 + .2 * worn) * (1. - .35 * bar(abs(c.y - .2), .03, px.y));
    float in_ = between(c, a, b, px).x * whole;
    near = mix(near, mix(wall * .55, panel, between(s, a, b, px).x), in_);
  }
  float open = inside(s, a, b, px) * whole;
  vec2 g = c + slope * deep;
  float pane = inside(g, a, b, px);
  vec3 reveal = g.y < a.y ? trim * .95 : g.y > b.y ? wall * .3 : wall * .55;
  near = mix(near, reveal, open);

  /* ---------- The glass and its frame ---------- */
  float gap = (hi.x - lo.x) / posts;
  float side = abs(mod(g.x - lo.x + .5 * gap, gap) - .5 * gap), level = min(abs(g.y - lo.y), abs(hi.y - g.y));
  if (rail > .5) level = min(level, abs(g.y - .5 * (lo.y + hi.y)));
  if (kind > 2.5 && !street) level = min(level, abs(g.y - .95));
  float thin = kind > 1.5 ? .03 : .045;
  float frame = max(bar(side, thin, px.x), bar(level, thin, px.y));
  vec3 metal = kind < .5 && r1 > .45 ? vec3(.52, .5, .45) : r2 > .5 ? vec3(.05, .05, .052) : vec3(.2, .2, .2);
  float sun = 1.;
  #if NUM_DIR_LIGHTS > 0
    vec3 to = (vec4(directionalLights[0].direction, 0.) * viewMatrix).xyz;
    sun = inside(g + vec2(dot(to, T), to.y) / max(dot(to, N), .05) * deep, a, b, px);
  #endif
  // Blinds are down as far as somebody left them, and closed all over on some floors.
  float who = dice(vec3(id, seed + 11.));
  float drop = kind > 2.5 || street ? 0. : (hi.y - lo.y) * clamp((who - .42) * 1.5, 0., .8);
  float blind = clamp((g.y - hi.y + drop) / px.y + .5, 0., 1.) * step(.01, drop);
  bool above = kind > 2.5 && !street && (g.y < .95 || g.y > 3.45);

  /* ---------- The room behind it ---------- */
  float lit = uLit * mix(1., 1.5, dice(vec3(seed, id.y, 3.)));
  // Homes are lit a room at a time, offices a stretch of a floor at a time, and shops nearly all.
  float bays = street ? 1. : kind < .5 ? 1. : kind < 1.5 ? 2. : 4.;
  float room = floor(id.x / bays);
  float on = step(1. - (street ? min(.85, lit * 5.) : lit), dice(vec3(room, id.y, seed)));
  vec3 tone = street ? vec3(1., .72, .42) : mix(vec3(1., .6, .28), vec3(1., .76, .47), dice(vec3(seed, 7., id.y)) * step(.5, kind));
  float glow = .62;
  ${
    rooms
      ? /* glsl */ `if (on > .5 && far < 1.) {
    float w = bays * bay.x;
    vec3 at = vec3((id.x - room * bays) * bay.x + g.x, g.y, 0.);
    vec2 low = vec2(-.2, lo.y - (kind > 1.5 && !street ? .9 : .8)), high = vec2(w + .2, street ? 4.3 : bay.y - .35);
    if (kind > 2.5) low.y = .05;
    vec2 reach = (mix(low, high, step(0., slope)) - at.xy) / mix(slope, vec2(1e-3), vec2(lessThan(abs(slope), vec2(1e-3))));
    float back = street ? 8. : kind < .5 ? 4.5 : 7.;
    float go = min(back, min(reach.x, reach.y));
    vec2 hit = at.xy + slope * go;
    float fall = .35 + .65 / (1. + .12 * go * go);
    if (reach.y <= go) glow = slope.y > 0. ? .62 + 1.5 * step(abs(fract(go / 2.4) - .5), .09) * step(.2, fract(hit.x / 1.6)) : .16;
    else if (go < back) glow = .5 * fall;
    else {
      vec2 f = fract(vec2(hit.x * .7 + seed, hit.y * .8));
      glow = (.62 - .4 * step(.55, dice(vec3(floor(hit.x * .7 + seed), floor(hit.y * .8), room))) * step(.12, f.x) * step(.14, f.y)) * fall;
    }
    // Desks and counters along the window.
    if (reach.y > 1.2 && at.y + slope.y * 1.2 < low.y + 1.05) glow = min(glow, .1 + .1 * dice(vec3(floor((at.x + slope.x * 1.2) * 1.4), id)));
    glow = mix(glow * 1.25, .62, far);
  }`
      : "glow = (.35 + .65 * dice(vec3(id.yx, seed + 3.))) * (.45 + .75 * c.y / bay.y);"
  }
  glow = mix(glow, .5, blind);
  if (above) { glow = 0.; gCoat = min(gCoat, .3); }
  vec3 dark = mix(vec3(.03, .036, .043), vec3(.38, .44, .48) * (.75 + .5 * r3), gCoat);
  vec3 behind = mix(above ? dark * .6 : dark, vec3(.46, .42, .35) * (.45 + .55 * sun), blind * .8);
  near = mix(near, behind, open * pane);
  near = mix(near, metal * (.4 + .6 * sun), open * pane * frame);

  /* ---------- And what all that comes to from afar ---------- */
  float cover = (min(hi.x, bay.x) - lo.x) * ((kind > 2.5 && !street ? bay.y : hi.y) - lo.y) / (bay.x * bay.y) * step(0., p.y) * step(1., top);
  float share = kind > 2.5 ? .8 : .72;
  diffuseColor.rgb = mix(near, mix(mix(face, wall * .5, kind > .5 && kind < 1.5 ? .4 : 0.), dark, cover * share), far);
  gPane = mix(open * pane * (1. - frame), cover * share, far);
  gOn = mix(on, street ? .7 : lit, far);
  gGlow = tone * mix(glow, .62, far) * 1.05;
  gTilt = (vec2(dice(vec3(id, seed)), dice(vec3(id.yx, seed + 2.))) - .5) * (kind > 2.5 ? .035 : .02) * (1. - far);
}`;

export function fronts(lamps: Lamps, light: boolean): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.88, metalness: 0 });
  m.customProgramCacheKey = () => `city-fronts:${light}`;
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { uLit: lamps, uNoise: { value: noiseTexture() } });
    s.vertexShader = s.vertexShader
      .replace("#include <common>", `#include <common>\nattribute vec4 wall;\nattribute vec3 ends;${HEAD}`)
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvWall = wall;\nvEnds = ends;\nvRoof = step(.5, normal.y);\nvPlace = (modelMatrix * vec4(position, 1.)).xyz;\nvOut = mat3(modelMatrix) * normal;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>${HEAD}${TOOLS}`)
      .replace("#include <color_fragment>", `#include <color_fragment>\n${FRONT(!light)}`)
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = mix(roughnessFactor, .12, gPane);")
      .replace("#include <metalnessmap_fragment>", "#include <metalnessmap_fragment>\nmetalnessFactor = mix(metalnessFactor, gCoat, gPane);")
      // No two panes of a front hang in quite the same plane, so each has its own bit of sky.
      .replace("#include <normal_fragment_maps>", "#include <normal_fragment_maps>\nif (gPane > 0.) normal = normalize(normal + gPane * (viewMatrix * vec4(vOut.z * gTilt.x, gTilt.y, -vOut.x * gTilt.x, 0.)).xyz);")
      // A low sun in a whole wall of glass would be a white hole in the picture, and in the river below it.
      .replace("#include <lights_fragment_end>", "#include <lights_fragment_end>\nvec3 glint = reflectedLight.directSpecular;\nreflectedLight.directSpecular *= min(1., .55 / max(max(glint.r, glint.g), max(glint.b, 1e-4)));")
      .replace("#include <emissivemap_fragment>", "#include <emissivemap_fragment>\ntotalEmissiveRadiance += gGlow * gPane * gOn;");
  };
  return m;
}
