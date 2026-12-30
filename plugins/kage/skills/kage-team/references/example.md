# One team, from start to end

The person says: "Add tags to posts. I want to filter by them on the site."

## Plan

`show_sandbox` shows the services `web`, `api` and `db`, and the workspace `main` with the code of both.

| Builder | Workspace | Owns | Done when |
| --- | --- | --- | --- |
| api | `api-dev` | `api` | Tests pass, and `/posts?tag=x` answers through the intercept |
| web | `web-dev` | `web` | The page filters, using the real `api` |

The contract, written first:

```
## posts by tag
GET /posts?tag=<name>  200 [{id, title, tags: string[]}]
An unknown tag answers 200 with an empty list.
```

## Prepare

- `add_workspace` `api-dev` with `go_1_23`, and `web-dev` with `nodejs_22`.
- Clone, and make the branches `team/api` and `team/web`.
- Make the board in `main`.

## Work

Both builders start together, each with its brief. `web` builds against the contract with made-up data while `api` writes the real thing.

`api` intercepts its service, 8080 to 3000, and tells `web`:

```
10:42 api-dev to web-dev: /posts?tag= is live on http://api:8080
```

`web` reads its inbox before its last step, drops the made-up data, and calls `http://api:8080`. It finds that posts without tags answer `null`, not `[]`, and says so in `inbox/api-dev.md`. `api` has already finished, so the orchestrator continues it with that message. It fixes it, adds a test, and reports again.

## Put together

A reviewer reads each branch. The one for `web` finds that a tag with a space in it breaks the link, so `web` is sent back and fixes it.

The orchestrator then brings `team/api` and then `team/web` into `main`, and runs the tests after each. It tries the filter through `http://web`, ends both intercepts, and tells the person what was done, what was checked, and that `api-dev` and `web-dev` can be deleted.
