import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));

/** Adds the two skills, the four agents and the connection to a sandbox: the one named, or the one chosen at sign-in. What the person set themselves wins. */
export default async function kage(_input, options = {}) {
  return {
    config: async (cfg) => {
      cfg.skills = { ...cfg.skills, paths: [...(cfg.skills?.paths ?? []), join(here, "skills")] };
      const dir = join(here, "skills/kage-team/agents-opencode");
      const agents = readdirSync(dir).map((file) => {
        const [, head, ...body] = readFileSync(join(dir, file), "utf8").split(/^---$/m);
        return [
          file.replace(/\.md$/, ""),
          {
            mode: "subagent",
            description: JSON.parse(head.match(/^description: (.*)$/m)[1]),
            permission: Object.fromEntries([...head.matchAll(/^  (\w+): deny$/gm)].map((m) => [m[1], "deny"])),
            prompt: body.join("---").trim(),
          },
        ];
      });
      cfg.agent = { ...Object.fromEntries(agents), ...cfg.agent };
      const url = `https://dev.usekage.dev/mcp${options.sandbox ? `/${options.sandbox}` : ""}`;
      cfg.mcp = { kage: { type: "remote", url }, ...cfg.mcp };
    },
  };
}
