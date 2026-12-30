import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));

/** Adds the two skills, the worker agent and, when a sandbox is named, its MCP server. What the person set themselves wins. */
export default async function kage(_input, options = {}) {
  return {
    config: async (cfg) => {
      cfg.skills = { ...cfg.skills, paths: [...(cfg.skills?.paths ?? []), join(here, "skills")] };
      const [, head, prompt] = readFileSync(join(here, "agents/kage-worker.md"), "utf8").split(/^---$/m);
      const description = head.match(/^description: (.*)$/m)[1];
      cfg.agent = { "kage-worker": { mode: "subagent", description, prompt: prompt.trim() }, ...cfg.agent };
      if (options.sandbox) cfg.mcp = { kage: { type: "local", command: ["kage", "mcp", options.sandbox] }, ...cfg.mcp };
    },
  };
}
