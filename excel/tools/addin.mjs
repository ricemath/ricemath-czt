// Add-in tool for the Excel custom functions. Standard library only.
//   functions-json [--check]  write or check generated/functions.json from the JSDoc blocks
//   check-manifest            check manifest.xml
//   build <out>               compile and copy everything the add-in needs into <out>
// Option --root <dir> sets the excel directory (default: the directory above this file).
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const GUID = /^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$/;
const WASM_NAME = "ricemath_czt.wasm";

// Files that the build writes below <out>. The manifest may name only these.
const BUILD_FILES = ["functions.html", "functions.json", "manifest.xml", "excel/src/register.js"];

class Failure extends Error {}

function fail(message) {
  throw new Failure(message);
}

/** Map a TypeScript type text to a metadata type and dimensionality. */
function metaType(text, where) {
  const t = text.trim();
  const table = {
    number: ["number", "scalar"],
    string: ["string", "scalar"],
    boolean: ["boolean", "scalar"],
    "number[][]": ["number", "matrix"],
    "number | string": ["any", "scalar"],
  };
  const hit = table[t];
  if (hit === undefined) {
    fail(`${where}: type "${t}" has no metadata form`);
  }
  return { type: hit[0], dimensionality: hit[1] };
}

/** Parse the @customfunction blocks of one source text. */
export function parseFunctions(source, file) {
  const found = [];
  const pattern = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{]+?)\s*\{/g;
  for (const match of source.matchAll(pattern)) {
    const [, body = "", tsName = "", signature = "", returnType = ""] = match;
    const lines = body.split("\n").map((line) => line.replace(/^\s*\*? ?/, "").trimEnd());
    let id;
    const descriptionLines = [];
    const docs = new Map();
    let current;
    for (const line of lines) {
      const tag = /^@(\w+)\s*(.*)$/.exec(line);
      if (tag !== null) {
        const [, name = "", rest = ""] = tag;
        current = undefined;
        if (name === "customfunction") {
          id = rest.trim();
        } else if (name === "param") {
          const parts = /^(\w+)\s*(.*)$/.exec(rest);
          const paramName = parts?.[1] ?? "";
          docs.set(paramName, parts?.[2] ?? "");
          current = paramName;
        }
      } else if (current !== undefined) {
        if (line.trim() !== "") {
          docs.set(current, `${docs.get(current)} ${line.trim()}`);
        }
      } else if (id === undefined && line.trim() !== "") {
        descriptionLines.push(line.trim());
      }
    }
    if (id === undefined || id === "") {
      continue;
    }
    const description = descriptionLines.join(" ");
    if (description === "") {
      fail(`${file}: function ${id} has no description`);
    }
    const parameters = [];
    const names = signature
      .split(",")
      .map((part) => part.trim())
      .filter((part) => part !== "");
    for (const entry of names) {
      const parts = /^(\w+)\s*:\s*(.+)$/s.exec(entry);
      if (parts === null) {
        fail(`${file}: function ${id}: cannot read parameter "${entry}"`);
      }
      const [, name = "", type = ""] = parts;
      const text = (docs.get(name) ?? "").trim();
      if (text === "") {
        fail(`${file}: function ${id}: @param ${name} has no text`);
      }
      parameters.push({ name, description: text, ...metaType(type, `${id}.${name}`) });
    }
    for (const name of docs.keys()) {
      if (!parameters.some((p) => p.name === name)) {
        fail(`${file}: function ${id}: @param ${name} is not a parameter`);
      }
    }
    const result = metaType(returnType, `${id} result`);
    found.push({ id, name: id, description, parameters, result, tsName });
  }
  return found.map(({ tsName: _unused, ...rest }) => rest);
}

function sourceFiles(root) {
  const dir = join(root, "src");
  return readdirSync(dir)
    .filter((name) => name.endsWith(".ts"))
    .sort()
    .map((name) => join(dir, name));
}

/** Build the text of functions.json. */
export function functionsJsonText(root) {
  const all = [];
  for (const file of sourceFiles(root)) {
    all.push(...parseFunctions(readFileSync(file, "utf8"), file));
  }
  const ids = new Set();
  for (const f of all) {
    if (ids.has(f.id)) {
      fail(`function ${f.id} is defined twice`);
    }
    ids.add(f.id);
  }
  all.sort((a, b) => (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
  return `${JSON.stringify({ functions: all }, null, 2)}\n`;
}

function runFunctionsJson(root, check) {
  const text = functionsJsonText(root);
  const target = join(root, "generated", "functions.json");
  if (!check) {
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, text);
    console.log(`wrote ${target}`);
    return;
  }
  if (!existsSync(target)) {
    fail(`${target} does not exist: run functions-json`);
  }
  const have = readFileSync(target, "utf8").split("\n");
  const want = text.split("\n");
  for (let i = 0; i < Math.max(have.length, want.length); i += 1) {
    if (have[i] !== want[i]) {
      let owner = "(none)";
      for (let j = Math.min(i, want.length - 1); j >= 0; j -= 1) {
        const hit = /^\s*"id": "(\w+)"/.exec(want[j] ?? "");
        if (hit !== null) {
          owner = hit[1];
          break;
        }
      }
      fail(
        `functions.json is out of date at line ${String(i + 1)} (function ${owner}):\n` +
          `  generated: ${want[i] ?? "(end)"}\n  file:      ${have[i] ?? "(end)"}`,
      );
    }
  }
  console.log("functions.json is up to date");
}

/** Check that the XML is well formed: tags nest, and there is one root. */
function checkWellFormed(xml) {
  const stack = [];
  let roots = 0;
  const attrs = `(?:[^>"']|"[^"]*"|'[^']*')*?`;
  const tags = new RegExp(
    `<!--[\\s\\S]*?-->|<\\?[\\s\\S]*?\\?>|<(/?)([\\w:.-]+)(${attrs})(/?)>`,
    "g",
  );
  let last = 0;
  for (const m of xml.matchAll(tags)) {
    const between = xml.slice(last, m.index);
    last = m.index + m[0].length;
    if (stack.length === 0 && between.trim() !== "") {
      fail("manifest has text outside the root element");
    }
    if (m[2] === undefined) {
      continue;
    }
    const [, closing, name, , selfClosing] = m;
    if (closing === "/") {
      if (stack.pop() !== name) {
        fail(`manifest is not well formed: unexpected </${name}>`);
      }
    } else if (selfClosing !== "/") {
      if (stack.length === 0) {
        roots += 1;
      }
      stack.push(name);
    } else if (stack.length === 0) {
      roots += 1;
    }
  }
  if (stack.length !== 0 || roots !== 1) {
    fail("manifest is not well formed: unclosed element or no single root");
  }
}

function runCheckManifest(root) {
  const path = join(root, "manifest.xml");
  if (!existsSync(path)) {
    fail(`${path} does not exist`);
  }
  const xml = readFileSync(path, "utf8");
  checkWellFormed(xml);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!GUID.test(id.trim())) {
    fail(`manifest Id "${id}" is not a GUID`);
  }
  const nsPattern = /<bt:String\s+id="Functions\.Namespace"\s+DefaultValue="([^"]*)"/;
  const namespace = nsPattern.exec(xml)?.[1];
  if (namespace !== "CZT") {
    fail(`manifest namespace is "${String(namespace)}", not CZT`);
  }
  const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  if (version !== `${String(pkg.version)}.0`) {
    fail(`manifest Version "${String(version)}" must be "${String(pkg.version)}.0"`);
  }
  const urls = [...xml.matchAll(/<bt:Url\s+id="[^"]*"\s+DefaultValue="([^"]*)"/g)].map((m) => m[1]);
  if (urls.length === 0) {
    fail("manifest has no resource URL");
  }
  for (const url of urls) {
    const hit = /^https:\/\/localhost:3000\/(.+)$/.exec(url ?? "");
    if (hit === null || !BUILD_FILES.includes(hit[1] ?? "")) {
      fail(`manifest URL ${String(url)} is not a file that the build writes`);
    }
  }
  console.log("manifest is ok");
}

function run(command, args) {
  const result = spawnSync(command, args, { stdio: "inherit" });
  if (result.error !== undefined) {
    fail(`cannot run ${command}: ${result.error.message}`);
  }
  if (result.status !== 0) {
    fail(`${command} failed with status ${String(result.status)}`);
  }
}

function copy(from, to) {
  mkdirSync(dirname(to), { recursive: true });
  copyFileSync(from, to);
}

function runBuild(root, outArg) {
  if (outArg === undefined) {
    fail("build needs an output directory");
  }
  const out = resolve(outArg);
  const repo = resolve(root, "..");
  runFunctionsJson(root, true);
  mkdirSync(out, { recursive: true });
  run("tsc", [
    "-p",
    join(root, "tsconfig.json"),
    "--noEmit",
    "false",
    "--outDir",
    out,
    "--rootDir",
    repo,
  ]);
  copy(join(repo, "wasm", "js", "index.js"), join(out, "wasm", "js", "index.js"));
  const wasm = join(repo, "wasm", "js", WASM_NAME);
  if (existsSync(wasm)) {
    copy(wasm, join(out, WASM_NAME));
  } else {
    console.log(`SKIPPED: ${WASM_NAME} is not built; the wasm file is not copied`);
  }
  copy(join(root, "src", "functions.html"), join(out, "functions.html"));
  copy(join(root, "generated", "functions.json"), join(out, "functions.json"));
  copy(join(root, "manifest.xml"), join(out, "manifest.xml"));
  for (const name of BUILD_FILES) {
    if (!existsSync(join(out, name))) {
      fail(`build did not write ${name}`);
    }
  }
  console.log(`built ${out}`);
}

function main(argv) {
  const args = [...argv];
  let root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const at = args.indexOf("--root");
  if (at >= 0) {
    root = resolve(args[at + 1] ?? ".");
    args.splice(at, 2);
  }
  const [command, ...rest] = args;
  if (command === "functions-json") {
    runFunctionsJson(root, rest.includes("--check"));
  } else if (command === "check-manifest") {
    runCheckManifest(root);
  } else if (command === "build") {
    runBuild(root, rest[0]);
  } else {
    fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
  }
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main(process.argv.slice(2));
  } catch (error) {
    if (error instanceof Failure) {
      console.error(`FAILED: ${error.message}`);
      process.exit(1);
    }
    throw error;
  }
}
