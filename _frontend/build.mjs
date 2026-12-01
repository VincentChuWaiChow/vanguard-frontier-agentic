#!/usr/bin/env node
// Build the documentation site's front-end assets into static/ (git-ignored):
//   static/css/site.css   Tailwind CSS v4 (from _frontend/site.css)
//   static/js/app.js      site behaviour (from _frontend/app.js)
//   static/js/hero.js     Three.js hero, tree-shaken (from _frontend/hero.js)
//   static/js/chunks/*    Mermaid renderer, loaded only on pages with diagrams
//   static/fonts/*.woff2  self-hosted variable fonts (from @fontsource-variable)
//
// Run before `jekyll build` / `jekyll serve`:  npm run docs-site:build
// Deterministic: output depends only on committed sources and the lockfile.
import { spawn } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const require = createRequire(import.meta.url);
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const SRC = join(ROOT, "_frontend");
const OUT = join(ROOT, "static");

for (const dir of ["css", "js", "fonts"]) mkdirSync(join(OUT, dir), { recursive: true });

// 1. Tailwind CSS via the pinned @tailwindcss/cli (no network, no global install).
//    Runs concurrently with the independent esbuild step below.
const cliPkgPath = require.resolve("@tailwindcss/cli/package.json");
const cliPkg = JSON.parse(readFileSync(cliPkgPath, "utf8"));
const cliBin = typeof cliPkg.bin === "string" ? cliPkg.bin : Object.values(cliPkg.bin)[0];
const tailwind = new Promise((resolveCss, rejectCss) => {
  const child = spawn(
    process.execPath,
    [join(dirname(cliPkgPath), cliBin), "-i", join(SRC, "site.css"), "-o", join(OUT, "css", "site.css"), "--minify"],
    { cwd: ROOT, stdio: ["ignore", "inherit", "inherit"] },
  );
  child.on("error", rejectCss);
  child.on("close", (code) =>
    code === 0 ? resolveCss() : rejectCss(new Error("Tailwind CSS compilation failed")),
  );
});

// 2. JavaScript bundles (ES modules, minified, tree-shaken three.js).
const scripts = build({
  entryPoints: { app: join(SRC, "app.js"), hero: join(SRC, "hero.js") },
  outdir: join(OUT, "js"),
  bundle: true,
  format: "esm",
  splitting: true,
  chunkNames: "chunks/[name]-[hash]",
  minify: true,
  target: ["es2022"],
  legalComments: "eof",
  logLevel: "warning",
});

try {
  await Promise.all([tailwind, scripts]);
} catch (err) {
  console.error(`docs-site:build: ${err.message}`);
  process.exit(1);
}

// 3. Fonts.
const fonts = [
  ["@fontsource-variable/inter", "inter-latin-wght-normal.woff2"],
  ["@fontsource-variable/jetbrains-mono", "jetbrains-mono-latin-wght-normal.woff2"],
];
for (const [pkg, file] of fonts) {
  const from = join(dirname(require.resolve(`${pkg}/package.json`)), "files", file);
  copyFileSync(from, join(OUT, "fonts", file));
}

const report = ["css/site.css", "js/app.js", "js/hero.js", ...fonts.map(([, f]) => `fonts/${f}`)]
  .map((f) => `  ${relative(ROOT, join(OUT, f))}  ${(statSync(join(OUT, f)).size / 1024).toFixed(1)} KiB`)
  .join("\n");
console.log(`docs-site:build: wrote\n${report}`);
