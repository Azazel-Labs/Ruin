// Opens a VS Code of its own, with this extension and nothing else of yours, and does in it what editor.js says:
//   node plugins/vscode/test/run.mjs [VS Code's program] [the ruin command]
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const local = process.env.LOCALAPPDATA;
const code = process.argv[2] ?? (local ? join(local, "Programs/Microsoft VS Code/Code.exe") : "code");
const ruin = resolve(process.argv[3] ?? join(here, "../../../target/debug/ruin"));
const folder = mkdtempSync(join(tmpdir(), "ruin-vscode-"));
mkdirSync(join(folder, "ui"));
mkdirSync(join(folder, "user/User"), { recursive: true });
writeFileSync(join(folder, "user/User/settings.json"), JSON.stringify({ "ruin.path": ruin, "telemetry.telemetryLevel": "off" }));
writeFileSync(
  join(folder, "ui/main.rnx"),
  'mod parts;\n\npub fn App() {\n    <parts::Panel titel="A">\n        <p>Hi</p>\n    </parts::Panel>\n}\n',
);
writeFileSync(
  join(folder, "ui/parts.rnx"),
  "/// A box with a title.\npub fn Panel({ title: String, children }) {\n    <div><b>{title}</b>{children}</div>\n}\n",
);
const given = [
  join(folder, "ui"),
  `--extensionDevelopmentPath=${resolve(here, "..")}`,
  `--extensionTestsPath=${join(here, "editor.js")}`,
  `--user-data-dir=${join(folder, "user")}`,
  `--extensions-dir=${join(folder, "extensions")}`,
  "--disable-workspace-trust",
  "--disable-updates",
  "--skip-welcome",
  "--skip-release-notes",
];
const { ELECTRON_RUN_AS_NODE: _, ...env } = process.env;
const failed = join(folder, "failed.txt");
// VS Code says much about itself on the way, and what went wrong here is in that file.
const { status, error } = spawnSync(code, given, { stdio: "ignore", env: { ...env, RUIN_FAILED: failed }, timeout: 180_000 });
if (existsSync(failed)) console.error(readFileSync(failed, "utf8"));
rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
if (error) console.error(error);
console.log(status === 0 ? "The extension does all it should" : `VS Code ended with ${status}`);
process.exit(status ?? 1);
