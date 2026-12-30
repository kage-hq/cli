// The four agents are written once, in skills/kage-team/agents. Codex and OpenCode want their own formats, made here.
// Run with --check in CI, so a change to one can't leave the others behind.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "skills/kage-team");
let stale = 0;
const put = (path, text) => {
  const file = join(root, path);
  let now;
  try {
    now = readFileSync(file, "utf8");
  } catch {}
  if (now === text) return;
  stale++;
  if (process.argv.includes("--check")) return console.error(`Out of date: ${path}`);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, text);
};
for (const file of readdirSync(join(root, "agents"))) {
  const [, head, ...rest] = readFileSync(join(root, "agents", file), "utf8").split(/^---$/m);
  const body = rest.join("---").trim();
  const get = (k) => head.match(new RegExp(`^${k}: (.*)$`, "m"))[1];
  if (body.includes('"""') || body.includes("\\")) throw new Error(`${file}: can't be written as TOML`);
  put(`agents-codex/${get("name")}.toml`, `name = "${get("name")}"\ndescription = ${JSON.stringify(get("description"))}\ndeveloper_instructions = """\n${body}\n"""\n`);
  put(`agents-opencode/${get("name")}.md`, `---\ndescription: ${get("description")}\nmode: subagent\n---\n\n${body}\n`);
}
if (stale && process.argv.includes("--check")) process.exit(1);
