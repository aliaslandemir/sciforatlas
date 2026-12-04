import { lstat, readdir, rm } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import path from "node:path";

// Fixed generated paths only: never accepts arbitrary filesystem paths.
const root = fileURLToPath(new URL("../", import.meta.url));
const dryRun = process.argv.slice(2).includes("--dry-run");
if (process.argv.slice(2).some((arg) => arg !== "--dry-run")) {
  throw new Error("Usage: npm run clean -- [--dry-run]");
}
async function entries(relative) {
  try {
    const target = path.join(root, relative);
    if ((await lstat(target)).isSymbolicLink()) {
      throw new Error(`Refusing to traverse a linked directory: ${relative}`);
    }
    return await readdir(target, { withFileTypes: true });
  } catch (error) {
    if (error.code === "ENOENT") return [];
    throw error;
  }
}
async function remove(relative) {
  try {
    await lstat(path.join(root, relative));
  } catch (error) {
    if (error.code === "ENOENT") return;
    throw error;
  }
  console.log(`${dryRun ? "Would remove" : "Removing"} ${relative}`);
  if (!dryRun)
    await rm(path.join(root, relative), { recursive: true, force: true });
}
// Validate parent directories before removing any nested outputs.
for (const relative of [
  "src-tauri",
  "src-tauri/target",
  "src-tauri/target/release",
  "node_modules",
]) {
  await entries(relative);
}
for (const relative of [
  "dist",
  "tsconfig.tsbuildinfo",
  "coverage",
  "src-tauri/gen",
]) {
  await remove(relative);
}
for (const relative of ["node_modules/.vite", "node_modules/.vite-temp"]) {
  await remove(relative);
}
for (const entry of await entries("src-tauri/target")) {
  const relative = `src-tauri/target/${entry.name}`;
  if (entry.name !== "release") {
    await remove(relative);
    continue;
  }
  for (const artifact of await entries(relative)) {
    // Keep runnable desktop applications and any existing installers.
    if (["sciforatlas", "sciforatlas.exe", "bundle"].includes(artifact.name))
      continue;
    await remove(`${relative}/${artifact.name}`);
  }
}
console.log(
  "Source, lockfiles, dependencies, documents and release app preserved.",
);
