/**
 * Whoever is at the controls: one of the people of `standing.ts`, sat down. Metres, in the seat's own frame: the floor is
 * at y = 0 and the person faces +z.
 */
import * as THREE from "three";
import { v3, type V3 } from "./kit";
import { makeStanding, type Foot, type Hand, type StandingOptions } from "./standing";
import { still } from "./still";

/** Whoever sits here is always seen through glass, so one finish does for all of them. */
const WHOLE = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.72 });

export interface Seated {
  /** Height of the cushion over the floor. */
  cushion: number;
  /** What each hand holds, left then right. The person's left is +x. */
  hands: [V3, V3];
  /** Where the balls of the feet rest. */
  feet?: [V3, V3];
  /** Which of the six. */
  who?: NonNullable<StandingOptions["who"]>;
  /** Never seen from close by, so that the head is light too. */
  far?: boolean;
}
export function makePerson(parent: THREE.Object3D, o: Seated) {
  const hand = (at: V3, s: number): Hand => ({ at: [at.x, at.y, at.z], fingers: [-0.25 * s, 0.1, 1], palm: [-0.5 * s, -0.8, -0.25], grip: 0.85, out: 0.3 });
  const foot = (ball: V3, s: number): Foot => ({ at: [ball.x, ball.y - 0.025, ball.z - 0.13], yaw: s * 0.12, pitch: -0.25 });
  const feet = o.feet ?? [v3(0.17, 0.03, 0.62), v3(-0.17, 0.03, 0.62)];
  const { group } = makeStanding({
    who: o.who ?? 2,
    // At the height that the seat, the wheel and the pedals are made for.
    tall: 1.78,
    vest: "#f2561d",
    detail: "light",
    face: !o.far,
    // Leaning back against the seat, and looking a little down at the ground ahead.
    pose: { hips: [0, o.cushion + 0.09, -0.09], lean: -0.16, bend: 0.06, look: [0.2, 0], hands: [hand(o.hands[0], 1), hand(o.hands[1], -1)], feet: [foot(feet[0], 1), foot(feet[1], -1)] },
  });
  const { geometry } = group.children[0] as THREE.Mesh<THREE.BufferGeometry>;
  const g = new THREE.BufferGeometry();
  for (const name of ["position", "normal", "color"]) g.setAttribute(name, geometry.getAttribute(name));
  g.setIndex(geometry.index);
  const person = new THREE.Mesh(still(g), WHOLE);
  person.name = "person";
  parent.add(person);
  return person;
}

/* ---------- For src/studio.ts ---------- */
export function exhibit() {
  const g = new THREE.Group();
  const seat = new THREE.Mesh(new THREE.BoxGeometry(0.5, 0.45, 0.5), new THREE.MeshStandardMaterial({ color: "#333", roughness: 0.9 }));
  seat.position.set(0, 0.225, 0.02);
  g.add(seat);
  makePerson(g, { cushion: 0.45, hands: [v3(0.2, 0.68, 0.36), v3(-0.2, 0.68, 0.36)] });
  return { object: g, reach: 1.2 };
}
