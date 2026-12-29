/** El PNG se hace en la ventana: el SVG de `zka-editor`, dibujado a 3×. */

const ESCALA = 3;

export async function png(svg: string): Promise<number[]> {
  const imagen = new Image();
  imagen.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  await imagen.decode();
  const lienzo = document.createElement("canvas");
  lienzo.width = Math.round(imagen.naturalWidth * ESCALA);
  lienzo.height = Math.round(imagen.naturalHeight * ESCALA);
  const dibujo = lienzo.getContext("2d");
  if (!dibujo || !lienzo.width || !lienzo.height) throw new Error("lienzo");
  dibujo.drawImage(imagen, 0, 0, lienzo.width, lienzo.height);
  const blob = await new Promise<Blob | null>((listo) => lienzo.toBlob(listo, "image/png"));
  if (!blob) throw new Error("lienzo");
  return Array.from(new Uint8Array(await blob.arrayBuffer()));
}
