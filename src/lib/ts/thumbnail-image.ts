const IMAGE_WIDTH = 640;
const IMAGE_HEIGHT = 560;
const MAX_CACHED = 300;

const cache = new Map<string, Promise<string>>();
let lastDrawing: Promise<unknown> = Promise.resolve();

async function loadImage(source: string): Promise<HTMLImageElement> {
  const image = new Image();
  image.src = source;
  await image.decode();
  return image;
}

async function drawTopOfPage(svgUrl: string): Promise<string | null> {
  const image = await loadImage(svgUrl);
  const canvas = document.createElement("canvas");
  const context = canvas.getContext("2d");
  if (!context || !image.naturalWidth || !image.naturalHeight) return null;
  canvas.width = IMAGE_WIDTH;
  canvas.height = IMAGE_HEIGHT;
  context.fillStyle = "#ffffff";
  context.fillRect(0, 0, IMAGE_WIDTH, IMAGE_HEIGHT);
  context.drawImage(image, 0, 0, IMAGE_WIDTH, (IMAGE_WIDTH * image.naturalHeight) / image.naturalWidth);
  const picture = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, "image/png"));
  return picture && URL.createObjectURL(picture);
}

async function createPicture(svg: string): Promise<string> {
  const svgUrl = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
  const picture = await drawTopOfPage(svgUrl).catch(() => null);
  if (!picture) return svgUrl;
  URL.revokeObjectURL(svgUrl);
  return picture;
}

function forgetOldest() {
  const oldest = cache.entries().next().value;
  if (!oldest) return;
  cache.delete(oldest[0]);
  oldest[1].then((url) => URL.revokeObjectURL(url));
}

export function pagePicture(svg: string): Promise<string> {
  const cached = cache.get(svg);
  if (cached) return cached;
  if (cache.size >= MAX_CACHED) forgetOldest();
  const picture = lastDrawing.then(() => createPicture(svg));
  lastDrawing = picture;
  cache.set(svg, picture);
  return picture;
}
