import { copyFile, mkdir, readdir, readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(scriptDir, "../..");
const require = createRequire(path.join(root, "src/package.json"));
const sharp = require("sharp");

const sourceDir = path.join(root, "public/assets/brand");
const targetDir = path.join(root, "src/public/assets/brand");

await mkdir(targetDir, { recursive: true });
const entries = (await readdir(sourceDir)).filter((name) => name.endsWith(".svg")).sort();

if (entries.length === 0) {
  throw new Error(`No SVG brand assets found in ${sourceDir}`);
}

for (const file of entries) {
  await copyFile(path.join(sourceDir, file), path.join(targetDir, file));
}

// Generate lightweight 2x Retina WebP runtime derivatives from the canonical SVGs so the
// desktop WebView decodes ~10-15 KB native bitmaps instead of >1 MB base64-embedded SVGs.
async function extractRasterFromSvg(svgPath) {
  const content = await readFile(svgPath, "utf8");
  const match = content.match(/data:image\/png;base64,([A-Za-z0-9+/=\s]+)/);
  if (match) {
    return Buffer.from(match[1], "base64");
  }
  return sharp(svgPath, { density: 300 }).png().toBuffer();
}

const runtimeWebpSpecs = [
  {
    source: "brand-lockup-teteloso.svg",
    output: "brand-lockup-teteloso.webp",
    resize: { width: 408, height: 128, fit: "inside", withoutEnlargement: true },
  },
  {
    source: "brand-mascot-genie.svg",
    output: "brand-mascot-genie.webp",
    resize: { width: 160, height: 160, fit: "contain", background: { r: 0, g: 0, b: 0, alpha: 0 } },
  },
];

for (const spec of runtimeWebpSpecs) {
  const raster = await extractRasterFromSvg(path.join(sourceDir, spec.source));
  await sharp(raster)
    .ensureAlpha()
    .resize(spec.resize)
    .webp({ quality: 92, alphaQuality: 100, effort: 6 })
    .toFile(path.join(targetDir, spec.output));
}

console.log(
  `Synced ${entries.length} brand SVG asset(s) and generated ${runtimeWebpSpecs.length} 2x WebP runtime asset(s) in src/public/assets/brand/`
);
