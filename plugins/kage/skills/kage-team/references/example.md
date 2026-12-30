# One team, from start to end

The person says: "Add tags to posts. I want to filter by them on the site."

**Plan.** `show_sandbox` shows the services `web`, `api` and `db`, and the workspace `main`. The orchestrator reads the code in `main` and splits the work: the API, and the page. It writes the contract:

```
GET /posts?tag=<name>  200 [{id, title, tags: string[]}]
An unknown tag answers 200 with an empty list.
```

**Prepare.** `start_job` gives it a pass. It adds the workspaces `api-dev` and `web-dev`, both with `copy_of` `main`: each has the repository and its packages a few seconds later.

**Build.** It calls `assign_task` for both, and starts two `kage-builder` agents, each with its own pass and brief.

- `api-dev` writes to the orchestrator: "The route is up on port 3000." The orchestrator calls `intercept_service`, `api` to `api-dev`, 8080 to 3000, and tells `web-dev`.
- `web-dev` was working with made-up data. On its next call Kage tells it that a message is waiting. It switches to `http://api:8080`, and finds that posts without tags answer `null` and not `[]`. It tells `api-dev`, which fixes it and adds a test.
- `api-dev` calls `finish_task` with `keep_running`, because `web-dev` uses its code. `web-dev` finishes, and its workspace stops.

**Check.** The orchestrator assigns a `kage-reviewer` to `web-dev`, which starts again. The reviewer finds that a tag with a space breaks the link. The orchestrator assigns the same workspace to the builder again, with a new pass and that one fault. It is fixed in a few minutes.

**Combine.** `send_changes` copies both parts to `main`. A `kage-integrator` there makes `team/tags`, brings in `api-dev` and then `web-dev`, and runs the tests after each.

**Close.** `end_intercept` for `api`. `end_job` deletes `api-dev` and `web-dev`, because their work was sent on, and leaves `main` running, because the person had it open before. The orchestrator tells the person what was done and checked, that the branch `team/tags` is in `main`. The sandbox goes to sleep by itself.
