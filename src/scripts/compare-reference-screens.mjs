import { copyFile, mkdir, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const scriptDirectory = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(scriptDirectory, "../..");
const captures = path.join(root, "src/test-results/screens");
const evidence = path.join(root, process.env.REFERENCE_EVIDENCE_DIR ?? "evals/traces/task-9");
const savedCaptures = path.join(evidence, "captures");
const crops = path.join(evidence, "reference-crops");
await mkdir(savedCaptures, { recursive: true });
await mkdir(crops, { recursive: true });

const composite = path.join(root, "data/raw/ui/teteloso_screens.png");
const referenceScreens = [
  { name: "dashboard", reference: "data/raw/ui/teteloso_interface.png", capture: "dashboard.png" },
  { name: "tasks", reference: "data/raw/ui/teteloso_task_interface.png", capture: "tasks.png" },
  { name: "agenda", reference: "data/raw/ui/teteloso_agenda_interface.png", capture: "agenda.png" },
];
const montageRegions = [
  { name: "notifications", extract: { left: 0, top: 0, width: 1536, height: 535 }, capture: "notifications-montage-viewport.png" },
  { name: "reports", extract: { left: 0, top: 546, width: 768, height: 478 }, capture: "reports-montage-viewport.png" },
  { name: "settings", extract: { left: 768, top: 546, width: 768, height: 478 }, capture: "settings-montage-viewport.png" },
];

for (const region of montageRegions) {
  await sharp(composite).extract(region.extract).png().toFile(path.join(crops, `${region.name}.png`));
}

for (const file of [
  "dashboard.png",
  "tasks.png",
  "agenda.png",
  "notifications.png",
  "notifications-montage-viewport.png",
  "reports.png",
  "reports-montage-viewport.png",
  "settings.png",
  "settings-montage-viewport.png",
]) {
  await copyFile(path.join(captures, file), path.join(savedCaptures, file));
}
await sharp(path.join(captures, "reports-montage-viewport.png")).resize(768, 478, { fit: "fill" }).png().toFile(path.join(savedCaptures, "reports-at-montage-scale.png"));
await sharp(path.join(captures, "settings-montage-viewport.png")).resize(768, 478, { fit: "fill" }).png().toFile(path.join(savedCaptures, "settings-at-montage-scale.png"));

const pairs = [
  ...referenceScreens.map((screen) => ({
    name: screen.name,
    reference: path.join(root, screen.reference),
    capture: path.join(captures, screen.capture),
  })),
  ...montageRegions.map((region) => ({
    name: region.name,
    reference: path.join(crops, `${region.name}.png`),
    capture: path.join(captures, region.capture),
  })),
];

const results = [];
for (const pair of pairs) {
  const [reference, capture] = await Promise.all([pair.reference, pair.capture].map(async (file) => {
    const image = sharp(file);
    const metadata = await image.metadata();
    if (!metadata.width || !metadata.height) throw new Error(`Could not read dimensions for ${file}`);
    return image.resize(pair.name === "reports" || pair.name === "settings" ? 768 : metadata.width,
      pair.name === "reports" || pair.name === "settings" ? 478 : metadata.height,
      { fit: "fill" }).removeAlpha().raw().toBuffer({ resolveWithObject: true });
  }));
  if (reference.info.width !== capture.info.width || reference.info.height !== capture.info.height) {
    throw new Error(`${pair.name}: reference/capture dimensions differ`);
  }
  let pixelsOverThreshold = 0;
  let totalChannelError = 0;
  const pixels = reference.info.width * reference.info.height;
  for (let index = 0; index < reference.data.length; index += 3) {
    const red = Math.abs(reference.data[index] - capture.data[index]);
    const green = Math.abs(reference.data[index + 1] - capture.data[index + 1]);
    const blue = Math.abs(reference.data[index + 2] - capture.data[index + 2]);
    if (Math.max(red, green, blue) > 32) pixelsOverThreshold += 1;
    totalChannelError += red + green + blue;
  }
  results.push({
    screen: pair.name,
    dimensions: `${reference.info.width}x${reference.info.height}`,
    pixelsOverThreshold32Percent: Number((pixelsOverThreshold / pixels * 100).toFixed(2)),
    meanAbsoluteChannelError: Number((totalChannelError / (pixels * 3)).toFixed(2)),
  });
}

const report = { threshold: 32, note: "Metrics are a visual-difference aid, not a pass/fail fidelity claim.", screens: results };
await writeFile(path.join(evidence, "visual-comparison.json"), `${JSON.stringify(report, null, 2)}\n`);
for (const result of results) {
  console.log(`${result.screen} ${result.dimensions}: ${result.pixelsOverThreshold32Percent}% pixels differ >32 RGB; mean channel error ${result.meanAbsoluteChannelError}`);
}
