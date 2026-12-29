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

// Full-size transparent mascot on a 1024x1024 canvas (no opaque backdrop/plate)
// so the app icon renders with a transparent background and full silhouette scale.
const trimmedMascot = await sharp(mascotSvg, { density: 400 })
  .trim()
  .ensureAlpha()
  .toBuffer();

const master1024 = await sharp(trimmedMascot)
  .resize(944, 944, { fit: "contain", background: { r: 0, g: 0, b: 0, alpha: 0 } })
  .extend({ top: 40, bottom: 40, left: 40, right: 40, background: { r: 0, g: 0, b: 0, alpha: 0 } })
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

console.log("Generated transparent full-size app icons (icon.png, 32x32, 128x128, 128x128@2x, icon.icns, tray-icon.png)");
