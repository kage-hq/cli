# Starting the team in Codex and ChatGPT

You are the orchestrator. This skill asks you to delegate: start sub-agents for the parts of the plan, in parallel. They get the Kage tools from your session, so connect the sandbox there and not in an agent's file.

## Create the agents

A Codex plugin can't carry agents, so create them once. Copy the files from this skill's `agents-codex/` folder, as they are:

- for this project: `.codex/agents/`
- for all your projects: `~/.codex/agents/`

Ask the person which, unless they already said. Each file has the three fields Codex needs: `name`, `description` and `developer_instructions`. If Codex doesn't offer the new agents yet, they appear in a new session. Until then, start the built-in `worker` and put the `developer_instructions` at the top of the task.

ChatGPT on the web has no agent files. Ask for sub-agents directly, with the same text at the top of each task.

## Start them

Call `assign_task` for each part first. Then spawn one agent for each, all before you wait for any:

```
Spawn kage-builder as "api-dev" with this task: <the filled-in brief for api-dev>
Spawn kage-builder as "web-dev" with this task: <the filled-in brief for web-dev>
Then wait for both.
```

The names of the tools differ between versions. Look for the ones that spawn an agent, send it a follow-up, wait for it and close it, and use what you have. If a task name can't hold a dash, use `api_dev`, and keep the workspace's real name in the brief.

- When a part must be fixed, call `assign_task` again for a new pass, and give it to the same agent as a follow-up. It still knows what it did.
- Don't wait while there is work of your own to do.
- Codex limits how many agents run at once. If one is refused, start it when another has finished.
- Close agents whose part is combined.
- While agents work, they and you write with Kage's `send_message`. Kage tells each on its next call.
- Codex gives every agent the same tools. Kage still refuses what is outside its part.

## A team that comes back

If the project will use the same team again, and the person agrees, save one file for each part in `.codex/agents/`, such as `api-builder.toml`: the instructions of `kage-builder`, followed by that part's workspace, service, ports and checks. Never a pass: those are new each time.
