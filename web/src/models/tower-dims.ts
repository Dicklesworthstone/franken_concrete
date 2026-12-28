/**
 * The preheater's tower in plain numbers, in the line frame of preheater-dims.ts, which says where they come from.
 * The figure beside the scene reads them too, and it must not bring the 3D library along.
 */
export const TOWER = {
  /** Column lines. The middle line has no inner column: the ducts pass there. */
  x: [-60.2, -48.7, -36.7],
  z: [-5.2, 4.3, 15.6],
  floors: [13, 26.5, 41.2, 55, 68.7, 81.8, 92.9],
  calciner: { x: -40.4, z: 0, r: 3.5, bottom: 22.2, top: 49.6 },
  chamber: { x: -39.2, half: 2.15, bottom: 10.6, top: 18.6 },
  /** Tertiary air duct: radius, and its line down the far side of the kiln. */
  tertiary: { r: 1.3, z: -7.6 },
  downcomer: { x: -65, z: 4.4, r: 1.95 },
  fan: { x: -73.5, y: 3.6, z: 4.4, r: 1.75, rpm: 740, kW: 2500 },
} as const;
