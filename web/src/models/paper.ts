/** A canvas to paint a texture on, on the page or in a worker, where there is no document to ask for one. */
export function paper(width: number, height: number): HTMLCanvasElement {
  if (typeof document === "undefined") return new OffscreenCanvas(width, height) as unknown as HTMLCanvasElement;
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [width, height];
  return canvas;
}
