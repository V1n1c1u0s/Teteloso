import { copyFile, mkdir, readdir } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(scriptDir, "../..");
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

console.log(`Synced ${entries.length} brand SVG asset(s) from public/assets/brand/ to src/public/assets/brand/`);
