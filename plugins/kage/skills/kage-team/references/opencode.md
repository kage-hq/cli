# Starting the team in OpenCode

You are the orchestrator, in a primary agent such as `build`. You start sub-agents with the `task` tool. They get the Kage tools from your session, so there is nothing to connect.

## Which agents you have

With the Kage plugin, the four agents are already there: `kage-scout`, `kage-builder`, `kage-tester` and `kage-reviewer`.

If the `task` tool doesn't list them, create them. Copy the files from this skill's `agents-opencode/` folder, as they are, into `.opencode/agents/` for this project, or `~/.config/opencode/agents/` for all. OpenCode reads them when it starts, so ask the person to restart it. Until then, use `subagent_type: "general"` and put the text of the agent's file, below its `---` lines, at the top of the prompt.

## Start them

One `task` call for each builder, all in the same message, so that they work side by side:

```
task(
  subagent_type: "kage-builder",
  description: "Build tags in the api",
  prompt: <the filled-in brief for api-dev>
)
task(
  subagent_type: "kage-builder",
  description: "Build the tag filter",
  prompt: <the filled-in brief for web-dev>
)
```

You get the reports when all of them have finished, and can't answer anybody before that. So:

- Plan in rounds. Write every contract before a round, and put parts that wait for each other in different rounds.
- Agents in the same round write to each other on the board.
- Each result has a `task_id`. To send an agent back to work, call `task` again with that `task_id` and the new instructions. It still knows everything it did.

## A team that comes back

If the project will use the same team again, and the person agrees, save one file for each part in `.opencode/agents/`, such as `api-builder.md`: the text of `kage-builder`, followed by that part's workspace, service, ports and checks.
