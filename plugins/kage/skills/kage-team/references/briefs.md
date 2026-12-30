# Briefs to fill in

An agent knows its purpose from its own instructions, and nothing about this job. The brief tells it. Replace everything in angle brackets, and leave no line out: write "none" instead. The pass comes from `assign_task`.

## Builder

```
Sandbox: <blog-demo>
Your workspace: <api-dev>
Your pass: <task-…>. Send it on every Kage call.

Task: <what is true when you are done, not how to do it>
Out of scope: <what the others do, and what nobody does>
Code: <https://github.com/acme/blog>, commit <3f2a91c>. Your branch: <team/api>
Files that are yours: <api/>

Contracts:
<GET /posts?tag=<name> answers 200 [{id, title, tags: string[]}]. An unknown tag answers 200 [].>

Your code answers for: <the service api, port 8080. Listen on 0.0.0.0:3000 and tell me when it is up.>
Others: <web-dev builds the page and waits for your route.>

Done when:
- <npm test passes>
- <curl "http://api:8080/posts?tag=x" answers as in the contract>

Keep running when you finish: <yes, web-dev uses it | no>
You may: commit on your branch. <push: no>
```

## Tester

```
Sandbox: <blog-demo>
Your workspace: <checks>
Your pass: <task-…>. Send it on every Kage call.

Whose code is running: <api comes from api-dev, web from web-dev>
Contracts:
<the same text the builders got>
Follow this path: <open the site, choose a tag, see only its posts>
Builders still working: <web-dev>
Keep tests on the branch: <team/checks, from commit 3f2a91c | none>
```

## Reviewer

```
Sandbox: <blog-demo>
Your workspace: <api-dev>. Its builder has closed.
Your pass: <task-…>. Send it on every Kage call.

Branch: <team/api>, started from commit <3f2a91c>
The task was: <the builder's task and "done when">
Contracts:
<the ones it touches>
The builder's report:
<from show_job>
Keep running when you finish: <no>
```

## Integrator

```
Sandbox: <blog-demo>
Your workspace: <main>
Your pass: <task-…>. Send it on every Kage call.

Make the branch: <team/tags>, from commit <3f2a91c>
Bring in, in this order: <.git/kage/api-dev.patch, .git/kage/web-dev.patch>
What each part does: <a line for each>
Done when: <npm test passes, and the page filters by tag through http://web>
Keep running when you finish: <no>
You may: commit on that branch. <push: no>
```

## Sending an agent back

```
Your new pass: <task-…>. The old one no longer works. Same workspace, <api-dev>.
<The reviewer | The tester> found this in your part:
<the call or the line, what happens, what should happen>
Fix it, run <the check> again, commit, and finish the task as before.
Nothing else in your brief has changed.
```
