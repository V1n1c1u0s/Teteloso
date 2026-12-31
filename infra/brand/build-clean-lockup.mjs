import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(scriptDir, "../..");
const require = createRequire(path.join(root, "src/package.json"));
const sharp = require("sharp");

const rawLockupPath = path.join(root, "data/raw/brand/brand-lockup-teteloso.jpeg");
const mascotSvgPath = path.join(root, "public/assets/brand/brand-mascot-genie.svg");
const outputSvgPath = path.join(root, "public/assets/brand/brand-lockup-teteloso.svg");

// 1. Decode the raw lockup JPEG and sample the uniform dark backdrop from the top-right corner.
const { data: raw, info } = await sharp(rawLockupPath)
  .ensureAlpha()
  .raw()
  .toBuffer({ resolveWithObject: true });
const { width, height } = info;

const cornerChannels = [[], [], []];
for (let y = 0; y < 20; y += 1) {
  for (let x = width - 20; x < width; x += 1) {
    const idx = (y * width + x) * 4;
    cornerChannels[0].push(raw[idx]);
    cornerChannels[1].push(raw[idx + 1]);
    cornerChannels[2].push(raw[idx + 2]);
  }
}
const bg = cornerChannels.map((ch) => {
  ch.sort((a, b) => a - b);
  return ch[Math.floor(ch.length / 2)];
});

// 2. Extract the lowercase "teteloso" wordmark (x >= 560) using color de-matting so
//    anti-aliased letter edges have zero dark fringe and enclosed counters (e, o) are transparent.
const wordmarkLeft = 560;
const wordmarkRegionWidth = width - wordmarkLeft;
const wordmarkRaw = Buffer.alloc(wordmarkRegionWidth * height * 4);
const dLow = 22;
const dHigh = 135;

for (let y = 0; y < height; y += 1) {
  for (let x = 0; x < wordmarkRegionWidth; x += 1) {
    const srcIdx = (y * width + (x + wordmarkLeft)) * 4;
    const dstIdx = (y * wordmarkRegionWidth + x) * 4;
    const r = raw[srcIdx];
    const g = raw[srcIdx + 1];
    const b = raw[srcIdx + 2];
    const dist = Math.hypot(r - bg[0], g - bg[1], b - bg[2]);
    if (dist <= dLow) continue;
    const alpha = dist >= dHigh ? 1 : (dist - dLow) / (dHigh - dLow);
    wordmarkRaw[dstIdx] = Math.max(0, Math.min(255, Math.round((r - (1 - alpha) * bg[0]) / alpha)));
    wordmarkRaw[dstIdx + 1] = Math.max(0, Math.min(255, Math.round((g - (1 - alpha) * bg[1]) / alpha)));
    wordmarkRaw[dstIdx + 2] = Math.max(0, Math.min(255, Math.round((b - (1 - alpha) * bg[2]) / alpha)));
    wordmarkRaw[dstIdx + 3] = Math.round(alpha * 255);
  }
}

const wordmarkTrimmed = await sharp(wordmarkRaw, {
  raw: { width: wordmarkRegionWidth, height, channels: 4 },
})
  .trim({ background: { r: 0, g: 0, b: 0, alpha: 0 }, threshold: 0 })
  .png()
  .toBuffer();
const wordmarkMeta = await sharp(wordmarkTrimmed).metadata();

// 3. Extract the spotless transparent flame-free mascot from brand-mascot-genie.svg.
const mascotSvg = readFileSync(mascotSvgPath, "utf8");
const pngMatch = mascotSvg.match(/data:image\/png;base64,([A-Za-z0-9+/=\s]+)/);
if (!pngMatch) {
  throw new Error(`Could not locate embedded PNG inside ${mascotSvgPath}`);
}
const mascotPng = Buffer.from(pngMatch[1], "base64");
const mascotResized = await sharp(mascotPng)
  .trim({ background: { r: 0, g: 0, b: 0, alpha: 0 }, threshold: 0 })
  .resize({ height: 520, fit: "inside", background: { r: 0, g: 0, b: 0, alpha: 0 } })
  .png()
  .toBuffer();
const mascotMeta = await sharp(mascotResized).metadata();

// 4. Compose tightly cropped lockup with balanced spacing and vertical centering.
const padX = 24;
const padY = 16;
const gap = 56;
const canvasWidth = padX * 2 + mascotMeta.width + gap + wordmarkMeta.width;
const canvasHeight = padY * 2 + Math.max(mascotMeta.height, wordmarkMeta.height);
const mascotTop = Math.round((canvasHeight - mascotMeta.height) / 2);
const wordmarkTop = Math.round((canvasHeight - wordmarkMeta.height) / 2) + 8;

const finalPng = await sharp({
  create: {
    width: canvasWidth,
    height: canvasHeight,
    channels: 4,
    background: { r: 0, g: 0, b: 0, alpha: 0 },
  },
})
  .composite([
    { input: mascotResized, left: padX, top: mascotTop },
    { input: wordmarkTrimmed, left: padX + mascotMeta.width + gap, top: wordmarkTop },
  ])
  .png({ compressionLevel: 9 })
  .toBuffer();

const svgContent = [
  '<?xml version="1.0" encoding="utf-8"?>',
  `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="${canvasWidth}" height="${canvasHeight}" viewBox="0 0 ${canvasWidth} ${canvasHeight}">`,
  "  <title>Teteloso brand lockup with genie mascot and wordmark</title>",
  '  <g id="brand-lockup-teteloso-artwork">',
  `    <image x="0" y="0" width="${canvasWidth}" height="${canvasHeight}" preserveAspectRatio="xMidYMid meet" xlink:href="data:image/png;base64,${finalPng.toString("base64")}" />`,
  "  </g>",
  "</svg>",
  "",
].join("\n");

writeFileSync(outputSvgPath, svgContent, "utf8");
console.log(
  `Built clean transparent lockup: ${canvasWidth}x${canvasHeight} (${(Buffer.byteLength(svgContent) / 1024).toFixed(1)} KB SVG)`
);
