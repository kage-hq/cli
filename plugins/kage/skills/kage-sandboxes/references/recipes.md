# Recipes

## Fix a bug in a running service

1. `show_sandbox`: the service is `api`, port 8080. The code is in the workspace `api-dev`.
2. See the bug from the outside: `run_command` `curl -s http://api:8080/posts/1` in `api-dev`.
3. Find the cause, write a failing test, fix it, run the tests.
4. `run_command` `PORT=3000 HOST=0.0.0.0 npm run dev` with `background: true`.
5. `intercept_service` `api` to `api-dev`, 8080 to 3000, and run the same `curl` again.
6. `end_intercept`, `stop_process`, and report.

## Set up a project from nothing

1. `add_service` for each thing it needs, such as `db` from `postgres:16` with `POSTGRES_PASSWORD`, and `redis` from `redis:7`.
2. `show_sandbox` until they run.
3. `git clone`, install, and point the project's settings at the services by name, such as `postgres://postgres:…@db:5432/postgres`.
4. Run its migrations and tests.

## Move a change from one workspace to another

Workspaces don't share files. Use git, by pushing a branch from one and fetching it in the other. For a small change that isn't ready to push, run `git diff` in one and give the output to `apply_patch` in the other.

## When something goes wrong

| What you see | What to do |
| --- | --- |
| "Say which workspace" | Pass `workspace` |
| "is stopped" | `start_workspace` |
| "A team of agents is working in this sandbox" | Send your `pass`. If you have none, you aren't part of that team: tell the person |
| "stopped answering, perhaps partway" | The sandbox restarted while your command ran. Look at what was done, such as with `git status`, then run it again |
| The first call is slow | The sandbox was idle and is waking. Wait, don't start over |
| A service is `failed` | `read_service_logs`, then `set_service_environment`, or a different image or port |
| Connection refused to a service | Check its `state` and port in `show_sandbox`, and use its name, not `localhost` |
| Intercepted, but no answer | Your code listens on `localhost`, has died, or the ports are the wrong way round |
| `old` doesn't match in `edit_file` | Read the file again and copy the text exactly |
| A command isn't found | The workspace lacks the package. Ask the person to add it, or add a workspace that has it |
| "belongs to" someone else | You are signed in as a person who can only look at that sandbox. Stop and tell them |
| "couldn't reach the sandbox platform" | A fault on Kage's side. Tell the person, and don't try to get around it |
