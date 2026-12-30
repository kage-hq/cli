# Starting the team in OpenCode

You are the orchestrator, in a primary agent such as `build`. You start sub-agents with the `task` tool, called `subagent` in OpenCode 2. They get the Kage tools from your session, so there is nothing to connect.

## Which agents you have

With the Kage plugin, the four agents are already there: `kage-builder`, `kage-tester`, `kage-reviewer` and `kage-integrator`. They don't have the tools that change the sandbox, or your local shell and files.

If the `task` tool doesn't list them, create them. Copy the files from this skill's `agents-opencode/` folder, as they are, into `.opencode/agents/` for this project, or `~/.config/opencode/agents/` for all. OpenCode reads them when it starts, so ask the person to restart it. Until then, use `subagent_type: "general"` and put the text of the agent's file, below its `---` lines, at the top of the prompt.

## Start them

Call `assign_task` for each part first. Then one `task` call for each builder, all in the same message, so that they work side by side:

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

In OpenCode 1 you get the reports when all of them have finished, and can't do anything before that. So:

- Plan in rounds. Write every contract before a round, and put parts that wait for each other in different rounds.
- You can't intercept a service during a round. Tell a builder whose code others need to keep it running, intercept when the round ends, and start the next round.
- Agents in the same round write to each other with Kage's `send_message`.
- Each result has a `task_id`. To send an agent back, call `assign_task` again for a new pass, then `task` with that `task_id`, the pass and the new instructions. It still knows everything it did.

## A team that comes back

If the project will use the same team again, and the person agrees, save one file for each part in `.opencode/agents/`, such as `api-builder.md`: the text of `kage-builder`, followed by that part's workspace, service, ports and checks. Never a pass: those are new each time.
