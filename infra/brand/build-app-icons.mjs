import { writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(scriptDir, "../..");
const require = createRequire(path.join(root, "src/package.json"));
const sharp = require("sharp");

const mascotSvg = path.join(root, "data/processed/brand/brand-mascot-genie.svg");
const iconsDir = path.join(root, "src-tauri/icons");

// Apple macOS HIG proportions on a 1024x1024 canvas:
// ~824x824 squircle centered (100px safe margin) with ~186px corner radius,
// transparent outside the rounded square so macOS never wraps it in a white box.
const squircleBaseSvg = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
  <defs>
    <linearGradient id="bg" x1="18%" y1="8%" x2="82%" y2="94%">
      <stop offset="0%" stop-color="#0d2b4a"/>
      <stop offset="52%" stop-color="#061629"/>
      <stop offset="100%" stop-color="#030a14"/>
    </linearGradient>
    <radialGradient id="halo" cx="50%" cy="46%" r="44%">
      <stop offset="0%" stop-color="#19d8ff" stop-opacity="0.34"/>
      <stop offset="55%" stop-color="#0c7fd8" stop-opacity="0.12"/>
      <stop offset="100%" stop-color="#030a14" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="rim" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#48ecff" stop-opacity="0.72"/>
      <stop offset="50%" stop-color="#0ea5e9" stop-opacity="0.38"/>
      <stop offset="100%" stop-color="#056494" stop-opacity="0.55"/>
    </linearGradient>
    <filter id="dropShadow" x="-10%" y="-8%" width="120%" height="122%">
      <feDropShadow dx="0" dy="18" stdDeviation="20" flood-color="#000000" flood-opacity="0.45"/>
    </filter>
  </defs>
  <rect x="96" y="96" width="832" height="832" rx="188" ry="188" fill="url(#bg)" filter="url(#dropShadow)"/>
  <rect x="96" y="96" width="832" height="832" rx="188" ry="188" fill="url(#halo)"/>
  <rect x="102" y="102" width="820" height="820" rx="182" ry="182" fill="none" stroke="url(#rim)" stroke-width="5"/>
</svg>`);

const trimmedMascot = await sharp(mascotSvg, { density: 400 })
  .trim()
  .ensureAlpha()
  .toBuffer();

const mascotForApp = await sharp(trimmedMascot)
  .resize(650, 650, { fit: "contain", background: { r: 0, g: 0, b: 0, alpha: 0 } })
  .png()
  .toBuffer();

const master1024 = await sharp(squircleBaseSvg)
  .composite([{ input: mascotForApp, left: 187, top: 184 }])
  .png()
  .toBuffer();

// Standard Tauri PNG icons
await sharp(master1024).resize(512, 512).png().toFile(path.join(iconsDir, "icon.png"));
await sharp(master1024).resize(256, 256).png().toFile(path.join(iconsDir, "128x128@2x.png"));
await sharp(master1024).resize(128, 128).png().toFile(path.join(iconsDir, "128x128.png"));
await sharp(master1024).resize(32, 32).png().toFile(path.join(iconsDir, "32x32.png"));

// Crisp transparent mascot icon for the macOS Menu Bar / system tray (44x44 @2x)
await sharp(trimmedMascot)
  .resize(40, 40, { fit: "contain", background: { r: 0, g: 0, b: 0, alpha: 0 } })
  .extend({ top: 2, bottom: 2, left: 2, right: 2, background: { r: 0, g: 0, b: 0, alpha: 0 } })
  .png()
  .toFile(path.join(iconsDir, "tray-icon.png"));

// Multi-resolution Apple .icns container (spec-compliant PNG chunks, works cross-platform)
const icnsEntries = [
  ["icp4", 16],
  ["icp5", 32],
  ["ic11", 32],
  ["icp6", 64],
  ["ic12", 64],
  ["ic07", 128],
  ["ic13", 256],
  ["ic08", 256],
  ["ic14", 512],
  ["ic09", 512],
  ["ic10", 1024],
];
const chunks = [];
let totalLength = 8;
for (const [osType, size] of icnsEntries) {
  const png = await sharp(master1024).resize(size, size).png().toBuffer();
  const header = Buffer.alloc(8);
  header.write(osType, 0, 4, "ascii");
  header.writeUInt32BE(png.length + 8, 4);
  chunks.push(header, png);
  totalLength += png.length + 8;
}
const fileHeader = Buffer.alloc(8);
fileHeader.write("icns", 0, 4, "ascii");
fileHeader.writeUInt32BE(totalLength, 4);
writeFileSync(path.join(iconsDir, "icon.icns"), Buffer.concat([fileHeader, ...chunks]));

console.log("Generated squircle app icons (icon.png, 32x32, 128x128, 128x128@2x, icon.icns, tray-icon.png)");
