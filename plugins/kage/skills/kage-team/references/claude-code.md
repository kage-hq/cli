# Starting the team in Claude Code

You are the orchestrator. You start sub-agents with the `Agent` tool. They get the Kage tools from your session, so there is nothing to connect.

## Which agents you have

With the Kage plugin, the four agents are already there: `kage:kage-builder`, `kage:kage-tester`, `kage:kage-reviewer` and `kage:kage-integrator`. They don't have the tools that change the sandbox, or your local shell and files.

If the `Agent` tool doesn't list them, create them. Copy the files from this skill's `agents/` folder into the project's `.claude/agents/`, as they are. Claude Code finds them within a few seconds, and they are then called `kage-builder` and so on, without `kage:`. If you may not write there, use `subagent_type: "general-purpose"` and put the text of the agent's file, below its `---` lines, at the top of the prompt.

## Start them

Call `assign_task` for each part first. Then one `Agent` call for each builder, all in the same message, so that they work side by side:

```
Agent(
  subagent_type: "kage:kage-builder",
  name: "api-dev",
  description: "Build tags in the api",
  prompt: <the filled-in brief for api-dev>
)
Agent(
  subagent_type: "kage:kage-builder",
  name: "web-dev",
  description: "Build the tag filter",
  prompt: <the filled-in brief for web-dev>
)
```

- `name` is the workspace's name, so that messages, reports and workspaces match.
- They run in the background. Each report comes to you by itself, so don't check again and again. Go on with your own part, or finish your turn and wait.

## Talk to them

- While an agent works, use Kage's `send_message`. Kage tells it on its next call.
- To send an agent back after it has closed, call `assign_task` again for a new pass, then use `SendMessage` with its name in `to`, and the pass in the text. It still knows everything it did. Don't start a new one for the same part.
- A sub-agent can't ask the person anything. It reports the question to you, and you ask.

## A team that comes back

If the project will use the same team again, and the person agrees, save one file for each part in `.claude/agents/`, such as `api-builder.md`: the text of `kage-builder`, followed by that part's workspace, service, ports and checks. Never a pass: those are new each time. Then a brief needs only the goal.
