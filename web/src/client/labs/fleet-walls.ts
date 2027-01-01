/**
 * What the buildings of San Antonio are drawn with, round a plant (`fleet-round.ts`) and along a truck's way
 * (`fleet-ride.ts`): faces with what the shader has to know of a wall, and the shader's own words for them.
 */
import * as THREE from "three";

/** What a face is, in the last number of `aWall`. A house is from 1 on, a workshop or a store from 2, a cooler on a roof from 7, a school from 8, a shop with its front to the street from 9, with what comes after the point to tell one from the next. */
export const [CONCRETE, HOUSE, SHOP, ROAD, ROOF, DOOR, LAMP, COOLER, SCHOOL, STORE] = [-1, 1, 2, 3, 4, 5, 6, 7, 8, 9];

/** Which front a building has: by what FEMA says it is used for (USES in data/make.py), by its area, and by its height to the eaves, m. */
export function front(use: number, area: number, tall: number): number {
  if (use === 1) return HOUSE;
  const large = area > 420 || tall > 5.5;
  if (use === 2 && (large || area > 200)) return SCHOOL;
  if (use === 3 && (large || area > 120)) return STORE;
  return large ? SHOP : HOUSE;
}

export const NOISE = `
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + 1.0), f.x), f.y); }`;

/** Takes `uSky` and `uBeam`. */
export const TONE = `
// The photographs were taken under a high sun in haze. This gives them back their depth and their colour. Those round the
// plants are paler still, and what is grey in them has a tenth less green than red: fine sets both right.
vec3 deepen(vec3 c, float fine) {
  c = pow(c * mix(vec3(1.0), vec3(0.915, 1.0, 0.985), fine), vec3(mix(1.25, 1.42, fine))) * mix(1.3, 1.12, fine);
  return max(mix(vec3(dot(c, vec3(0.3, 0.6, 0.1))), c, mix(1.32, 1.18, fine)), 0.0);
}
/** What reaches the shade: the sky, and up close also what the sunlit ground round about throws back. */
vec3 shaded(float up, float fine) { return mix(uSky, vec3(dot(uSky, vec3(0.3, 0.6, 0.1))), 0.4 * fine) * (0.62 + 0.38 * up) + uBeam * 0.13 * fine; }`;

/**
 * A wall by its four numbers: metres along it and up it, its height, and what it is. `glow` is what comes out of its
 * windows. Takes `uSky` and `uNight`.
 */
export const WALL = `
float seam(float at, float every, float wide, float px) { float d = abs(fract(at / every + 0.5) - 0.5) * every; return smoothstep(wide + px, wide, d) * min(1.0, wide * 2.0 / max(px, 1e-4)); }
float box(vec2 p, vec2 half_, float px) { vec2 d = abs(p) - half_; return smoothstep(px, -px, max(d.x, d.y)); }
// The wall of a hall, 7.6 m to a bay: ribbed steel, or slabs that were cast on the ground and tilted up. Four bays in a row
// are one thing: docks for trucks, doors to drive in at, a front of glass under its canopy, or wall with a door in it.
vec3 hall(vec4 w, float id, float store, float px, out vec3 glow) {
  vec2 at = w.xy; float high = w.z, lane = floor(at.x / 7.6), x = at.x - (lane + 0.5) * 7.6;
  float pick = at.x < 0.0 ? 1.0 : hash(vec2(floor(lane * 0.25) * 1.7, id * 91.0)), one = at.x < 0.0 ? 0.5 : hash(vec2(lane, id * 57.0));
  float near = smoothstep(0.24, 0.06, px), close_ = smoothstep(0.10, 0.03, px), kind = fract(id * 7.31), side = high - at.y;
  bool steel = kind < 0.42 - 0.27 * store && high < 9.5;
  vec3 c = id < 0.24 ? vec3(0.54, 0.50, 0.42) : id < 0.42 ? vec3(0.41, 0.42, 0.41) : id < 0.60 ? vec3(0.49, 0.41, 0.30) : id < 0.84 ? vec3(0.63, 0.61, 0.56) : vec3(0.45, 0.47, 0.48);
  vec3 trim = kind < 0.15 ? vec3(0.10, 0.17, 0.14) : kind < 0.5 ? vec3(0.17, 0.15, 0.13) : kind < 0.75 ? vec3(0.27, 0.12, 0.08) : vec3(0.15, 0.20, 0.28);
  glow = vec3(0.0);
  c *= 0.93 + 0.14 * noise(at * vec2(0.25, 0.5) + id * 40.0);
  if (steel) {
    // A rib to every foot, lit on one flank. Gutters along the eaves, and a pipe down every other post.
    float r = (fract(at.x / 0.305) - 0.5) * 0.305;
    c *= 1.0 + close_ * (0.14 * smoothstep(0.035, 0.0, abs(r + 0.035)) - 0.26 * smoothstep(0.035, 0.0, abs(r - 0.035))) - 0.05 * near * step(0.5, fract(at.x / 1.22));
    c = mix(c, trim, smoothstep(-px, px, 0.28 - abs(side - 0.1)));
    c = mix(c, trim * 1.5, seam(at.x, 15.2, 0.06, px) * step(0.0, side));
  } else {
    // Each slab was its own pour. Joints between them, two grooves along them, a band of paint at the top, and rain has run down from there.
    c *= 0.95 + 0.10 * one;
    c *= 1.0 - 0.14 * noise(vec2(at.x * 2.3, at.y * 0.16)) * smoothstep(3.4, 0.0, side) * step(0.0, side);
    c = mix(c, mix(c, trim, 0.72), smoothstep(-px, px, 0.45 - abs(side - 0.5)) * step(0.3, kind));
    c *= 1.0 - 0.42 * max(seam(at.x, 7.6, 0.014, px), max(smoothstep(0.02 + px, 0.02, abs(side - 1.25)), smoothstep(0.02 + px, 0.02, abs(at.y - high * 0.52))) * min(1.0, 0.04 / px));
  }
  c *= 1.0 - 0.20 * smoothstep(1.1, 0.0, at.y) * (0.4 + 0.6 * noise(at * vec2(0.8, 2.0)));
  vec3 glass = vec3(0.030, 0.036, 0.042) + uSky * (0.05 + 0.10 * smoothstep(0.0, 3.2, at.y));
  vec2 lamp = vec2(9.0);
  if (pick < 0.27 - 0.20 * store && high > 5.0) {
    // Two docks to a bay: rubber all round the opening to seal it against a trailer, whose floor is 1.2 m up, and buffers below.
    vec2 p = vec2(abs(x) - 1.9, at.y - 2.72);
    c = mix(c, vec3(0.034, 0.034, 0.036), max(box(p, vec2(1.60, 1.70), px), box(vec2(abs(p.x) - 1.0, at.y - 0.92), vec2(0.13, 0.20), px)));
    vec3 leaf = vec3(0.58, 0.58, 0.55) * (1.0 - 0.35 * seam(p.y, 0.56, 0.012, px)) * (0.92 + 0.16 * hash(vec2(lane, sign(x))));
    c = mix(c, leaf, box(p + vec2(0.0, 0.14), vec2(1.24, 1.36), px));
    lamp = vec2(x, at.y - 4.75);
  } else if (pick < 0.40 - 0.26 * store) {
    if (mod(lane, 2.0) < 1.0) {
      vec2 p = vec2(x, at.y - 2.05);
      c = mix(c, trim, box(p, vec2(1.98, 2.17), px));
      c = mix(c, vec3(0.56, 0.56, 0.53) * (1.0 - 0.30 * close_ * step(0.55, fract(at.y / 0.12))) * (0.90 + 0.10 * smoothstep(0.0, 4.0, at.y)), box(p, vec2(1.83, 2.05), px));
      lamp = vec2(x, at.y - 4.6);
    }
  } else if (pick < (high < 5.8 ? 0.86 : 0.54 + 0.26 * store)) {
    // Panes between posts from the pavement up, the canopy over them, and its shade.
    vec2 p = vec2(x, at.y - 1.52);
    float posts = max(seam(x + 0.56, 1.12, 0.028, px), max(smoothstep(0.03 + px, 0.03, abs(at.y - 2.32)), step(at.y, 0.16)) * min(1.0, 0.06 / px));
    float pane = box(p, vec2(3.36, 1.50), px);
    vec3 in_ = glass + vec3(0.10, 0.095, 0.085) * noise(vec2(x * 1.3 + lane * 9.0, at.y * 1.1)) * near;
    c = mix(c, mix(in_, vec3(0.22, 0.215, 0.205), posts), pane);
    float shade = smoothstep(1.2, 3.1, at.y) * step(at.y, 3.25);
    c *= 1.0 - 0.45 * shade;
    c = mix(c, trim * 1.25, box(vec2(0.0, at.y - 3.44), vec2(9.0, 0.20), px));
    // After dark few are open. The others leave a lamp on at the back. Light comes from the ceiling, past shelves and racks.
    vec3 tone = mix(vec3(1.0, 0.76, 0.48), vec3(0.84, 0.93, 1.0), 0.8 * step(0.5, fract(id * 5.3)));
    float goods = 0.30 + 0.70 * smoothstep(0.35, 0.65, noise(vec2(x * 1.9 + lane * 5.0, at.y * 2.6))), open_ = pick < 0.30 || one < 0.16 ? 1.0 : one < 0.5 ? 0.22 : 0.04;
    glow = tone * pane * (1.0 - posts) * open_ * 0.30 * mix(goods * 0.55, 1.0, smoothstep(1.3, 2.7, at.y));
    if (high > 7.2) {
      float up = box(vec2(x, at.y - 5.5), vec2(3.3, 0.72), px) * (1.0 - 0.8 * seam(x + 0.56, 1.12, 0.03, px));
      c = mix(c, glass, up);
      glow += vec3(1.0, 0.86, 0.66) * up * step(0.80, one) * 0.22;
    }
  } else if (one < 0.34) {
    c = mix(c, trim * 1.6, box(vec2(x - 1.2, at.y - 1.06), vec2(0.50, 1.06), px));
    lamp = vec2(x - 1.2, at.y - 2.6);
  } else if (one > 0.70 && high > 5.0) c = mix(c, glass, box(vec2(abs(x) - 1.0, side - 1.9), vec2(0.72, 0.42), px));
  // A lamp over each door, and what it lights of the wall below it.
  glow += vec3(1.0, 0.70, 0.38) * (2.2 * box(lamp, vec2(0.16, 0.09), px) + 0.34 * step(lamp.y, 0.0) * exp(-dot(lamp, lamp) * 0.55) * c);
  return c;
}
// A school, a church or an office of the city's: brick or cast slabs between piers, a band of stone over every floor, and in each
// bay two wide windows. Some bays are a glazed entrance, and some have nothing, as a gymnasium has.
vec3 school(vec4 w, float id, float px, out vec3 glow) {
  vec2 at = w.xy; float high = w.z, lane = floor(at.x / 7.6), x = at.x - (lane + 0.5) * 7.6;
  float group = at.x < 0.0 ? 1.0 : hash(vec2(floor(lane * 0.25) * 2.3, id * 83.0));
  float floors = max(1.0, floor((high + 0.5) / 3.9)), tall = high / floors, level = clamp(floor(at.y / tall), 0.0, floors - 1.0), y = at.y - level * tall;
  vec3 c = id < 0.24 ? vec3(0.37, 0.22, 0.15) : id < 0.46 ? vec3(0.52, 0.40, 0.27) : id < 0.64 ? vec3(0.57, 0.50, 0.39) : id < 0.84 ? vec3(0.63, 0.60, 0.54) : vec3(0.50, 0.45, 0.38);
  vec3 stone = vec3(0.66, 0.63, 0.56);
  c *= 0.93 + 0.14 * noise(at * vec2(0.3, 0.6) + id * 40.0);
  if (id < 0.64) {
    // Bricks, in courses with broken joints.
    vec2 block = vec2(0.215, 0.076); float row = floor(at.y / block.y), u = at.x / block.x + 0.5 * mod(row, 2.0);
    vec2 in_ = abs(fract(vec2(u, at.y / block.y)) - 0.5) * block;
    float joint = 1.0 - smoothstep(0.004, 0.012 + px, min(block.x * 0.5 - in_.x, block.y * 0.5 - in_.y));
    c *= mix(1.0, (0.80 + 0.36 * hash(vec2(floor(u), row) + id * 31.0)) * (1.0 - 0.30 * joint), smoothstep(0.075, 0.02, px));
  } else c *= 1.0 - 0.35 * seam(at.x, 3.8, 0.014, px);
  float pier = seam(at.x, 7.6, 0.24, px);
  c = mix(c, mix(c, stone, 0.45), pier);
  c = mix(c, stone * (0.94 + 0.10 * noise(at * 3.0)), smoothstep(-px, px, 0.16 - abs(y - tall + 0.34)));
  glow = vec3(0.0);
  vec3 glass = vec3(0.030, 0.036, 0.042) + uSky * (0.05 + 0.10 * smoothstep(0.9, 2.9, y));
  bool way = group > 0.70 && group < 0.80 && level < 0.5;
  if (way) {
    vec2 p = vec2(x, y - 1.50);
    float pane = box(p, vec2(3.3, 1.50), px), bars = max(seam(x + 0.55, 1.10, 0.03, px), smoothstep(0.03 + px, 0.03, abs(y - 2.28)) * min(1.0, 0.06 / px));
    c = mix(c, mix(glass, vec3(0.16, 0.15, 0.14), bars), pane);
    c = mix(c, vec3(0.30, 0.29, 0.27), box(vec2(x, y - 3.22), vec2(3.7, 0.14), px));
    glow = vec3(1.0, 0.82, 0.58) * pane * (1.0 - bars) * 0.16 * (0.5 + 0.5 * smoothstep(0.6, 2.6, y));
  } else if (group < 0.80) {
    vec2 p = vec2(abs(x) - 1.75, y - 1.95);
    c *= 1.0 - 0.30 * box(p + vec2(0.0, 1.20), vec2(1.5, 0.14), px);
    c = mix(c, stone, box(p + vec2(0.0, 1.02), vec2(1.52, 0.07), px));
    float pane = box(p, vec2(1.40, 0.95), px), bars = max(max(seam(p.x + 0.467, 0.933, 0.028, px), smoothstep(0.022 + px, 0.022, abs(p.y + 0.35)) * min(1.0, 0.044 / px)), 1.0 - box(p, vec2(1.35, 0.90), px));
    float room = hash(vec2(lane * 2.0 + step(0.0, x), level) + id * 57.0);
    vec3 in_ = glass + vec3(0.20, 0.19, 0.16) * step(0.5, room) * step(1.9 - room * 1.6, p.y + 0.95) * (1.0 - uNight);
    c = mix(c, mix(in_, vec3(0.26, 0.25, 0.23), bars), pane);
    glow = vec3(1.0, 0.86, 0.66) * pane * (1.0 - bars) * step(0.88, room) * 0.24;
  }
  c *= 1.0 - 0.18 * smoothstep(0.9, 0.0, at.y);
  return c * (1.0 - 0.25 * smoothstep(0.4, 0.0, high - at.y) * smoothstep(0.3, 0.06, px));
}
vec3 wall(vec4 w, out vec3 glow) {
  float id = fract(w.w);
  vec2 at = w.xy; glow = vec3(0.0);
  float px = max(fwidth(at.x), fwidth(at.y));
  if (w.w < 0.0) return vec3(0.42, 0.40, 0.37) * (0.9 + 0.2 * noise(at * 0.7)) * (0.94 + 0.12 * noise(at * 9.0));
  if (w.w >= 9.0) return hall(w, id, 1.0, px, glow);
  if (w.w >= 8.0) return school(w, id, px, glow);
  if (w.w >= 7.0) {
    // A cooler: sheet steel with slits along its sides. Its lid has for a height less than nothing, which is half its width, and a fan to every square of it.
    vec3 c = (id < 0.5 ? vec3(0.50, 0.49, 0.45) : vec3(0.40, 0.41, 0.41)) * (0.92 + 0.16 * noise(at * 3.0 + id * 20.0));
    if (w.z < 0.0) {
      float r = length(vec2((fract(at.x / (-2.0 * w.z)) - 0.5) * -2.0 * w.z, at.y)) / -w.z, soft = px / -w.z;
      return mix(c, vec3(0.05), smoothstep(soft, -soft, r - 0.66) * (1.0 - 0.7 * smoothstep(soft, -soft, r - 0.16)));
    }
    float row = step(0.18 * w.z, at.y) * step(at.y, 0.86 * w.z) * step(0.12, abs(fract(at.x / 1.2 + 0.5) - 0.5));
    c *= 1.0 - row * mix(0.30, 0.62 * step(0.45, fract(at.y / 0.11)), smoothstep(0.06, 0.02, px));
    return c * (1.0 - 0.3 * smoothstep(0.25, 0.0, at.y));
  }
  // A street lamp: galvanised steel, and what shines at its end has a one for its first number.
  if (w.w >= 6.0) { glow = vec3(1.0, 0.70, 0.36) * 3.0 * step(0.5, w.x); return vec3(0.40, 0.41, 0.42); }
  if (w.w >= 5.0) {
    // A sectional door: four rows of pressed panels.
    vec2 cell = abs(fract(at / vec2(0.61, 0.53)) - 0.5) * vec2(0.61, 0.53);
    float press = smoothstep(0.0, 0.03 + px, max(cell.x - 0.22, cell.y - 0.17));
    vec3 c = mix(vec3(0.70, 0.68, 0.63), vec3(0.42, 0.34, 0.26), step(0.7, id)) * (0.97 - 0.14 * press) * (1.0 - 0.4 * seam(at.y, 0.53, 0.008, px));
    return c;
  }
  if (w.w >= 2.0) return hall(w, id, 0.0, px, glow);
  // Limestone, brick, siding and stucco.
  vec3 c = (id < 0.3 ? vec3(0.60, 0.52, 0.40) : id < 0.5 ? vec3(0.36, 0.20, 0.14) : id < 0.75 ? vec3(0.66, 0.64, 0.58) : id < 0.9 ? vec3(0.40, 0.45, 0.44) : vec3(0.52, 0.43, 0.30));
  c *= 0.92 + 0.16 * noise(at * vec2(0.6, 0.9) + id * 40.0);
  if (px < 0.16) {
    float near = smoothstep(0.16, 0.05, px);
    if (id < 0.5) {
      // Blocks of limestone, or bricks, in courses with broken joints.
      vec2 block = id < 0.3 ? vec2(0.56, 0.26) : vec2(0.215, 0.076);
      float row = floor(at.y / block.y), u = at.x / block.x + (id < 0.3 ? hash(vec2(row, id * 77.0)) : 0.5 * mod(row, 2.0));
      vec2 in_ = abs(fract(vec2(u, at.y / block.y)) - 0.5) * block;
      float joint = 1.0 - smoothstep(0.004, 0.012 + px, min(block.x * 0.5 - in_.x, block.y * 0.5 - in_.y));
      c *= mix(1.0, (0.80 + 0.36 * hash(vec2(floor(u), row) + id * 31.0)) * (1.0 - 0.30 * joint), near * (id < 0.3 ? 1.0 : smoothstep(0.075, 0.02, px)));
    } else if (id < 0.9) c *= 1.0 - 0.30 * near * seam(at.y, 0.19, 0.012, px);
    else c *= 1.0 + 0.12 * near * (noise(at * 14.0) - 0.5);
  }
  // A window or a door to a bay, on every floor. Not every bay has one.
  float bay = 3.1, floor_ = 3.0;
  float level = floor(at.y / floor_);
  vec2 cell = vec2(floor(at.x / bay), level), in_ = vec2(fract(at.x / bay) * bay, at.y - level * floor_);
  float pick = hash(cell + id * 91.0);
  vec2 half_ = vec2(0.62, 0.68);
  float high = 1.55;
  bool has = at.y > 0.0 && (level + 1.0) * floor_ < w.z + 0.9 && pick < 0.74;
  vec2 mid = in_ - vec2(bay * 0.5, high), off = abs(mid) - half_;
  float out_ = max(off.x, off.y);
  float pane = has ? smoothstep(px, -px, out_) : 0.0;
  float rim = has ? smoothstep(px, -px, out_ - 0.09) - pane : 0.0;
  c *= 1.0 - (has ? 0.35 * smoothstep(0.16, 0.0, abs(mid.y + half_.y + 0.14)) * step(abs(mid.x), half_.x + 0.12) * smoothstep(0.2, 0.06, px) : 0.0);
  c = mix(c, vec3(0.72, 0.70, 0.66), rim);
  float lit = step(hash(cell.yx + id * 57.0), 0.42);
  // Glass has the sky in it, more of it towards its top, over whatever hangs behind.
  vec3 glass = vec3(0.030, 0.036, 0.042) + uSky * (0.05 + 0.10 * smoothstep(-half_.y, half_.y, mid.y)) + vec3(0.16, 0.15, 0.13) * step(0.55, pick * 1.7) * step(mid.y, half_.y * (pick * 3.0 - 1.4)) * (1.0 - uNight);
  // Two sashes, one over the other.
  float bars = max(smoothstep(0.025 + px, 0.02, abs(mid.y)), smoothstep(0.02 + px, 0.012, abs(mid.x)) * step(id, 0.6)) * smoothstep(0.09, 0.03, px);
  c = mix(c, mix(glass, vec3(0.68, 0.66, 0.62), bars), pane);
  glow = vec3(1.0, 0.66, 0.34) * pane * lit * (0.6 + 0.8 * pick) * (1.0 - bars);
  // The footing, and the shade of the eaves.
  c = mix(c, vec3(0.40, 0.385, 0.36), smoothstep(px, -px, at.y - 0.2));
  return c * (1.0 - 0.30 * smoothstep(0.55, 0.0, w.z - at.y) * smoothstep(0.3, 0.06, px));
}`;

export type P = readonly [x: number, y: number, z: number];

/**
 * A ring of corners [x, z], against the clock seen from above with south at +z, moved inwards by so many metres. Less
 * where it is so narrow that the sides would meet.
 */
export function inset(ring: readonly (readonly [number, number])[], by: number): [number, number][] {
  const n = ring.length;
  let [area, round] = [0, 0];
  const inward = ring.map(([x, z], i) => {
    const [a, b] = ring[(i + 1) % n]!;
    const long = Math.hypot(a - x, b - z) || 1;
    area += (a * z - x * b) / 2;
    round += long;
    return [(b - z) / long, (x - a) / long] as const;
  });
  const d = Math.min(by, area / round);
  return ring.map(([x, z], i) => {
    const [[a, b], [c, e]] = [inward[(i + n - 1) % n]!, inward[i]!];
    const k = d / Math.max(0.3, 1 + a * c + b * e);
    return [x + (a + c) * k, z + (b + e) * k];
  });
}

/** Collects faces with what the shader wants to know of each corner. */
export function faces() {
  const [at, normal, wall]: [number[], number[], number[]] = [[], [], []];
  const [e, f, n] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3()];
  let sides = 0;
  /** One face, corners against the clock seen from outside. `w` holds the four numbers for each corner. A road is lit as if it were level. */
  const face = (p: readonly P[], w?: readonly (readonly [number, number, number, number])[], level = false) => {
    e.set(p[1]![0] - p[0]![0], p[1]![1] - p[0]![1], p[1]![2] - p[0]![2]);
    f.set(p[2]![0] - p[0]![0], p[2]![1] - p[0]![1], p[2]![2] - p[0]![2]);
    if (level) n.set(0, 1, 0);
    else n.crossVectors(e, f).normalize();
    for (let i = 2; i < p.length; i++)
      for (const k of [0, i - 1, i]) {
        at.push(...p[k]!);
        normal.push(n.x, n.y, n.z);
        wall.push(...(w ? w[k]! : [0, 0, 0, 0]));
      }
  };
  return {
    face,
    /** A roof or a floor: turned over if it looks the wrong way. */
    lid(p: readonly P[], what = 0, up = true) {
      const y = (p[1]![2] - p[0]![2]) * (p[2]![0] - p[0]![0]) - (p[1]![0] - p[0]![0]) * (p[2]![2] - p[0]![2]);
      face(y > 0 === up ? p : [...p].reverse(), what ? p.map(() => [0, 0, 0, what] as const) : undefined, what === ROAD);
    },
    /**
     * A roof under a photograph. Each corner has its colour from a place `from`, [x, z], further in: along its edge the
     * photograph has the shade of its walls and the grass beside it. Its sheets lie along `turn`, half turns from 0 to 1.
     */
    roof(p: readonly P[], from: readonly (readonly [number, number])[], turn: number) {
      const w = p.map(([x, , z], i) => [from[i]![0] - x, from[i]![1] - z, 1 + turn, 0] as const);
      const y = (p[1]![2] - p[0]![2]) * (p[2]![0] - p[0]![0]) - (p[1]![0] - p[0]![0]) * (p[2]![2] - p[0]![2]);
      if (y > 0) face(p, w);
      else face([...p].reverse(), w.reverse());
    },
    /** An upright wall from a to b, seen with a on the left, from `foot` up to a height at each end. */
    wall(a: readonly [number, number], b: readonly [number, number], base: number, down: number, ya: number, yb: number, what: number, peak?: number) {
      const true_ = Math.hypot(b[0] - a[0], b[1] - a[1]);
      // A wall has whole bays, so that no window or door is cut off at a corner. Those of a hall differ from side to side, and a short one has nothing in it.
      const bay = (what >= SHOP && what < ROAD) || what >= SCHOOL ? 7.6 : what >= HOUSE && what < SHOP ? 3.1 : 0;
      const long = bay ? Math.max(1, Math.round(true_ / bay)) * bay : true_;
      const from = bay < 5 ? 0 : true_ < 5.5 ? -20 : (sides++ % 24) * 4 * bay;
      const high = Math.min(ya, yb) - base;
      const p: P[] = [[a[0], base - down, a[1]], [b[0], base - down, b[1]], [b[0], yb, b[1]]];
      const w: [number, number, number, number][] = [[from, -down, high, what], [from + long, -down, high, what], [from + long, yb - base, high, what]];
      if (peak !== undefined) {
        p.push([(a[0] + b[0]) / 2, peak, (a[1] + b[1]) / 2]);
        w.push([from + long / 2, peak - base, high, what]);
      }
      p.push([a[0], ya, a[1]]);
      w.push([from, ya - base, high, what]);
      face(p, w);
    },
    /**
     * A cooler on a roof, or the wall between two shops if it is long and narrow. Round its middle [x, z]: its two sides,
     * the turn of the first from east against the clock, and its foot and its height.
     */
    cooler([x, z]: readonly [number, number], w: number, d: number, turn: number, foot: number, high: number, id: number) {
      const [c, s] = [Math.cos(turn), Math.sin(turn)];
      const half = Math.min(w, d) / 2;
      const kind = half <= 0.5 && Math.max(w, d) > 6 * half ? CONCRETE : COOLER + id;
      const p = (u: number, v: number) => [x + u * c - v * s, z - u * s - v * c] as const;
      const ring = [p(-w / 2, -d / 2), p(w / 2, -d / 2), p(w / 2, d / 2), p(-w / 2, d / 2)];
      ring.forEach((a, i) => this.wall(a, ring[(i + 1) % 4]!, foot, 0, foot + high, foot + high, kind));
      // The lid from above, along its longer side, with whole squares.
      const long = w >= d ? ring : [ring[1]!, ring[2]!, ring[3]!, ring[0]!];
      const end = Math.max(1, Math.round(Math.max(w, d) / (2 * half))) * 2 * half;
      const on = [[0, -half], [end, -half], [end, half], [0, half]] as const;
      face(long.map(([a, b]) => [a, foot + high, b] as const), on.map(([a, b]) => [a, b, -half, kind] as const));
    },
    done() {
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
      g.setAttribute("normal", new THREE.Float32BufferAttribute(normal, 3));
      g.setAttribute("aWall", new THREE.Float32BufferAttribute(wall, 4));
      return g;
    },
  };
}
