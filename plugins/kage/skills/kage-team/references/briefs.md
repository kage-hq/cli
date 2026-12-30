# Briefs to fill in

An agent knows its purpose from its own instructions, and nothing about this job. The brief tells it. Replace everything in angle brackets, and leave no line out: write "none" instead.

## Scout

```
Sandbox: <blog-demo>
Workspace: <main>. Pass workspace: "<main>" on every Kage call.
What the person wants: <their request, in their words>
Look closely at: <folders or services, if you know>
Don't change anything.
```

## Builder

```
Sandbox: <blog-demo>
Your workspace: <api-dev>. Pass workspace: "<api-dev>" on every Kage call.
Your branch: <team/api>, from commit <3f2a91c>

Goal: <what is true when you are done, not how to do it>
Out of scope: <what the others do, and what nobody does>
Files that are yours: <api/>

Service you own: <api, port 8080. Run yours on 3000.>
Contracts: ~/team/contracts.md in main, <section "posts by tag">
Others: <web-dev builds the page and waits for your route. tests tries the whole.>

Done when:
- <npm test passes>
- <curl "http://api:8080/posts?tag=x" answers through your intercept>

You may: commit on your branch. <push: no>
When you finish: <keep the intercept up, web-dev needs it>
```

## Tester

```
Sandbox: <blog-demo>
Your workspace: <tests>. Pass workspace: "<tests>" on every Kage call.
Contracts: ~/team/contracts.md in main
Whose code is running: <api is intercepted by api-dev, web by web-dev>
Follow this path: <open the site, choose a tag, see only its posts>
Send failures to: <~/team/inbox/api-dev.md, ~/team/inbox/web-dev.md>
Done when: every contract and the path have been tried
```

## Reviewer

```
Sandbox: <blog-demo>
Workspace to read in: <api-dev>. Pass workspace: "<api-dev>" on every Kage call.
Branch: <team/api>, started from commit <3f2a91c>
Its goal was: <the goal and "done when" from the builder's brief>
Contracts: ~/team/contracts.md in main, <section>
Its report: ~/team/reports/<api-dev>.md in main
Don't change anything.
```

## Sending an agent back

```
<The reviewer | The tester> found this in your part:
<the call or the line, what happens, what should happen>
Fix it, run <the check> again, commit, and report as before.
Nothing else in your brief has changed.
```
