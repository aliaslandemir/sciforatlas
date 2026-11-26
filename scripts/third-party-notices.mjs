import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, readdirSync, existsSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

// Include optional target dependencies so the inventory can be reviewed before packaging on each OS.
const cargo = JSON.parse(
  process.argv[2]
    ? readFileSync(process.argv[2], "utf8")
    : execFileSync(
        "cargo",
        [
          "metadata",
          "--manifest-path",
          "src-tauri/Cargo.toml",
          "--all-features",
          "--locked",
          "--offline",
          "--format-version",
          "1",
        ],
        { maxBuffer: 32 * 1024 * 1024 },
      ),
);
const lock = JSON.parse(readFileSync("package-lock.json", "utf8"));
const records = [];
const notices = new Map();
function collect(ecosystem, name, version, license, directory, licenseFile) {
  const files = new Set();
  if (directory && existsSync(directory)) {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      if (/^(licen[cs]e|copying|copyright|notice)([._-]|$)/i.test(entry.name)) {
        const path = join(directory, entry.name);
        if (entry.isFile()) files.add(path);
        else if (entry.isDirectory())
          for (const child of readdirSync(path, { withFileTypes: true }))
            if (child.isFile()) files.add(join(path, child.name));
      }
    }
    if (licenseFile && existsSync(join(directory, licenseFile)))
      files.add(join(directory, licenseFile));
  }
  const hashes = [];
  const id = `${ecosystem}:${name}@${version}`;
  for (const file of [...files].sort()) {
    const text = readFileSync(file, "utf8").replaceAll("\r\n", "\n").trim();
    const hash = createHash("sha256").update(text).digest("hex");
    hashes.push(hash);
    if (!notices.has(hash)) notices.set(hash, { text, packages: new Set() });
    notices.get(hash).packages.add(id);
  }
  records.push({
    ecosystem,
    name,
    version,
    license: license || "NOT DECLARED",
    notices: hashes,
  });
}
for (const [path, data] of Object.entries(lock.packages)) {
  if (!path) continue;
  const name = path.split("node_modules/").at(-1);
  collect("npm", name, data.version, data.license, path);
}
for (const p of cargo.packages) {
  if (!p.source) continue;
  collect(
    "cargo",
    p.name,
    p.version,
    p.license,
    dirname(p.manifest_path),
    p.license_file,
  );
}
records.sort((a, b) =>
  `${a.ecosystem}:${a.name}@${a.version}`.localeCompare(
    `${b.ecosystem}:${b.name}@${b.version}`,
  ),
);
writeFileSync(
  "docs/DEPENDENCY_LICENSES.json",
  JSON.stringify(records, null, 2) + "\n",
);
writeFileSync(
  "docs/THIRD_PARTY_NOTICES.txt",
  "Third-party licence and notice texts from locked dependencies.\nGenerated with node scripts/third-party-notices.mjs.\nSystem libraries and missing package files require platform review.\n\n" +
    [...notices]
      .sort(([a], [b]) => a.localeCompare(b))
      .map(
        ([hash, n]) =>
          `SHA-256: ${hash}\nPackages: ${[...n.packages].sort().join(", ")}\n\n${n.text}\n`,
      )
      .join("\n========================================\n\n"),
);
const missing = records.filter((r) => !r.notices.length);
console.log(
  `${records.length} packages; ${notices.size} distinct notice files; ${missing.length} packages without installed notice files.`,
);
console.log(
  missing
    .map((r) => `${r.ecosystem}:${r.name}@${r.version} (${r.license})`)
    .join("\n"),
);
