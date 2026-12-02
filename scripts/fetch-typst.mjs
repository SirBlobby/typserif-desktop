import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const typstCommit = "bd5ebec285505889e8ff1d4f68804ab147a699f3";
const typstRepository = "https://github.com/typst/typst.git";

const projectRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
const typstDir = join(projectRoot, "typst");

function runGit(...args) {
  execFileSync("git", ["-C", typstDir, ...args], { stdio: "inherit" });
}

function currentCommit() {
  try {
    return execFileSync("git", ["-C", typstDir, "rev-parse", "HEAD"], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
  } catch {
    return null;
  }
}

function fetchTypst() {
  const alreadyCloned = existsSync(join(typstDir, ".git"));
  if (alreadyCloned && currentCommit() === typstCommit) {
    console.log("Typst is already at the pinned commit");
    return;
  }

  if (!alreadyCloned) {
    mkdirSync(typstDir, { recursive: true });
    runGit("init", "--quiet");
  }
  const depth = alreadyCloned ? [] : ["--depth", "1"];
  runGit("fetch", ...depth, typstRepository, typstCommit);
  runGit("checkout", "--quiet", "--detach", typstCommit);
  console.log(`Typst is now at ${typstCommit}`);
}

try {
  fetchTypst();
} catch (error) {
  console.error(error.message);
  process.exit(1);
}
