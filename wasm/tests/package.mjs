// npm package test: build, pack, install the tarball offline, then load() with no argument.
// Run: node --test wasm/tests/package.mjs. Optional: RICEMATH_ORTHOPOLY_RESULTS=<fixture_results.tsv>.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const pkgDir = join(root, "wasm", "js");
const pkg = JSON.parse(await readFile(join(pkgDir, "package.json"), "utf8"));
/** @param {string} cmd @param {string[]} args @param {string} cwd */
function run(cmd, args, cwd) {
  const r = spawnSync(cmd, args, { cwd, encoding: "utf8", timeout: 50_000, maxBuffer: 1 << 28 });
  assert.ifError(r.error);
  assert.equal(r.status, 0, `${cmd} ${args.join(" ")}: ${r.stderr}`);
  return r.stdout;
}

let work = "", packed = /** @type {{filename: string, files: {path: string}[]}} */ ({}), installed = {};
before(async () => {
  run("bash", [join(root, "wasm", "build-npm.sh")], root);
  work = await mkdtemp(join(tmpdir(), "orthopoly-npm-"));
  [packed] = JSON.parse(run("npm", ["pack", "--json", "--pack-destination", work], pkgDir));
  const app = join(work, "app");
  await mkdir(app);
  await writeFile(join(app, "package.json"), JSON.stringify({ name: "app", private: true, type: "module" }));
  run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(work, packed.filename)], app);
  // Resolve the bare specifier from the install folder, as a user module there would.
  await writeFile(join(app, "entry.mjs"), 'export * from "@ricemath/orthopoly";\n');
  installed = await import(pathToFileURL(join(app, "entry.mjs")).href);
});
after(async () => { if (work) await rm(work, { recursive: true, force: true }); });

test("build-npm.sh puts the module and the licence files into wasm/js/", () => {
  for (const f of ["orthopoly.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"])
    assert.ok(existsSync(join(pkgDir, f)), `missing wasm/js/${f}`);
});

test("package.json is publishable and its version equals the root Cargo.toml version", async () => {
  assert.ok(!Object.hasOwn(pkg, "private"));
  const cargo = await readFile(join(root, "Cargo.toml"), "utf8");
  const version = cargo.match(/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m)?.[1];
  assert.equal(pkg.version, version);
  for (const f of ["orthopoly.js", "orthopoly.d.ts", "orthopoly.wasm", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"])
    assert.ok(pkg.files.includes(f), `files lacks ${f}`);
});

/** Reads the root Cargo.toml [package] fields that the npm metadata must match. */
async function rootCargo() {
  const cargo = await readFile(join(root, "Cargo.toml"), "utf8");
  const pkgSection = cargo.match(/^\[package\][\s\S]*?(?=^\[)|^\[package\][\s\S]*$/m)?.[0] ?? "";
  return {
    version: pkgSection.match(/^version\s*=\s*"([^"]+)"/m)?.[1],
    repository: pkgSection.match(/^repository\s*=\s*"([^"]+)"/m)?.[1],
  };
}

test("package.json repository.url is git+ the root Cargo.toml repository + .git, with directory wasm/js", async () => {
  const cargo = await rootCargo();
  assert.ok(cargo.repository, "repository: root Cargo.toml has no repository field");
  assert.equal(pkg.repository?.url, "git+" + cargo.repository + ".git", "repository.url: must be git+<Cargo.toml repository>.git");
  assert.equal(pkg.repository?.directory, "wasm/js", "repository.directory: must be wasm/js");
});

test("package.json homepage and bugs.url start with the root Cargo.toml repository", async () => {
  const cargo = await rootCargo();
  assert.ok(typeof pkg.homepage === "string" && pkg.homepage.startsWith(cargo.repository), "homepage: must start with the Cargo.toml repository");
  assert.ok(typeof pkg.bugs?.url === "string" && pkg.bugs.url.startsWith(cargo.repository), "bugs.url: must start with the Cargo.toml repository");
});

test("package.json version equals the root Cargo.toml version (version field)", async () => {
  const cargo = await rootCargo();
  assert.equal(pkg.version, cargo.version, "version: must equal the root Cargo.toml version");
});

test("the tarball contains no file that names ricemath-orthopoly-rust", () => {
  const tarball = join(work, packed.filename);
  const r = spawnSync("tar", ["-xzOf", tarball], { encoding: "latin1", maxBuffer: 1 << 28 });
  assert.equal(r.status, 0, `tar: ${r.stderr}`);
  assert.ok(!r.stdout.includes("ricemath-orthopoly-rust"), "tarball: a packed file names ricemath-orthopoly-rust");
  const names = packed.files.map(f => f.path).filter(p => /ricemath-orthopoly-rust/.test(p));
  assert.deepEqual(names, [], "tarball: a file name contains ricemath-orthopoly-rust");
});

test("the tarball lists the .wasm file and no file outside the files list", () => {
  const paths = packed.files.map(f => f.path).sort();
  assert.ok(paths.includes("orthopoly.wasm"));
  const allowed = new Set([...pkg.files, "package.json"]);
  assert.deepEqual(paths.filter(p => !allowed.has(p)), []);
  assert.deepEqual([...allowed].filter(p => !paths.includes(p)), []);
});

test("load() with no argument and load(bytes) match the recorded fixture results", async () => {
  let results = process.env.RICEMATH_ORTHOPOLY_RESULTS ?? join(root, "target", "wasm", "fixture_results.tsv");
  if (!existsSync(results)) {
    results = join(work, "fixture_results.tsv");
    await writeFile(results, run("cargo", ["run", "--locked", "--quiet", "--release", "-p", "ricemath-orthopoly-wasm", "--example", "fixture_results"], root));
  }
  const fromFile = await installed.load();
  const fromBytes = await installed.load(await readFile(join(pkgDir, "orthopoly.wasm")));
  const view = new DataView(new ArrayBuffer(8));
  const decode = (/** @type {string} */ hex) => { view.setBigUint64(0, BigInt("0x" + hex)); return view.getFloat64(0); };
  let checked = 0;
  for (const line of (await readFile(results, "utf8")).split("\n")) {
    const m = line.match(/^CALL\tf64\tlegendre_p\ti(\d+) x([0-9a-f]{16})\t0\tx([0-9a-f]{16})$/);
    if (!m) continue;
    const expected = decode(m[3]);
    assert.ok(Object.is(fromFile.f64.legendreP(Number(m[1]), decode(m[2])), expected), line);
    assert.ok(Object.is(fromBytes.f64.legendreP(Number(m[1]), decode(m[2])), expected), line);
    checked++;
  }
  assert.ok(checked > 0, "no legendre_p f64 line in the recorded results");
});
