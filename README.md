# testrail-arriba

[![Build](https://github.com/arriba-tools/testrail/actions/workflows/build.yml/badge.svg)](https://github.com/arriba-tools/testrail/actions/workflows/build.yml)
[![Lint](https://github.com/arriba-tools/testrail/actions/workflows/lint.yml/badge.svg)](https://github.com/arriba-tools/testrail/actions/workflows/lint.yml)
[![codecov](https://codecov.io/gh/arriba-tools/testrail/graph/badge.svg)](https://codecov.io/gh/arriba-tools/testrail)

A TestRail CLI for the manual test workflows [trcli](https://github.com/gurock/trcli) doesn't cover:
results with per-step outcomes and inline screenshots, attachments on runs, and browsing by the IDs
TestRail shows.

```
testrail-arriba test list R201 --status untested,retest          # what is left in a run
testrail-arriba test view T1001                                  # its steps
testrail-arriba result add --test T1001 -s passed --steps s.json # record the outcome
```

- [Install](#install)
- [Commands](#commands)
  - Browse: [project](#project), [suite](#suite), [section](#section), [case](#case),
    [milestone](#milestone), [plan](#plan), [run](#run), [test](#test), [status](#status)
  - Record: [result](#result), [attachment](#attachment)
  - The rest: [api](#api), [auth](#auth), [upgrade](#upgrade)
- [Options for every command](#options-for-every-command)
- [Step results](#step-results)
- [Use with Claude](#use-with-claude)

## Install

Download a binary from the [releases](https://github.com/arriba-tools/testrail/releases) and put
it on your `PATH`, or build it from source:

```
cargo install --git https://github.com/arriba-tools/testrail
```

Then log in with [`auth login`](#auth).

## Commands

| Command | Does |
|---------|------|
| [`project`](#project) | Lists and shows projects |
| [`suite`](#suite) | Lists a project's suites |
| [`section`](#section) | Lists a project's sections, as a tree if you like |
| [`case`](#case) | Finds cases, and shows one with its steps |
| [`milestone`](#milestone) | Lists and shows milestones |
| [`plan`](#plan) | Lists plans, and shows one with its runs |
| [`run`](#run) | Lists and shows runs, including those inside a plan |
| [`test`](#test) | Lists a run's tests, and shows one with its steps and results |
| [`status`](#status) | Lists the result statuses, custom ones included |
| [`result`](#result) | Lists results, or adds one with per-step outcomes |
| [`attachment`](#attachment) | Lists, adds, downloads, and deletes attachments |
| [`api`](#api) | Calls any TestRail endpoint |
| [`auth`](#auth) | Logs in and out, and shows the login or its key |
| [`upgrade`](#upgrade) | Installs the latest release |

How they fit together:

```
Project
├── Suite → Section → Case (C39)     the test and its steps
├── Milestone
├── Plan → Run (R201)                run list --plan
└── Run (R201)                       run list -p
      └── Test (T1001)               one case in a run
            └── Result               added with result add, never edited
```

- An ID can be plain, prefixed as TestRail shows it (`C39`, `R201`, `T1001`), or the page's URL.
- `-p` or `--project` takes a project's ID, name, or URL.
- Lists of cases, plans, runs, tests, and results stop at 50 and say so. `-l` or `--limit <N>` changes
  that, and `--all` returns every one.

### project

| Command | Does |
|---------|------|
| `project list` | Lists projects, only open ones with `--active`, or finished ones with `--completed` |
| `project view <PROJECT>` | Shows a project |

### suite

| Command | Does |
|---------|------|
| `suite list -p <PROJECT>` | Lists a project's suites |

### section

| Command | Does |
|---------|------|
| `section list -p <PROJECT>` | Lists sections. `-s` or `--suite <SUITE>` is needed when the project has several suites |
| `section list -p <PROJECT> --tree` | Indents them under their parents |

### case

| Command | Does |
|---------|------|
| `case list -p <PROJECT>` | Lists cases |
| `case view <CASE>` | Shows a case with its preconditions, steps, and custom text |

| Option of `list` | Only cases |
|------------------|------------|
| `-s`, `--suite <SUITE>` | In this suite. Needed when the project has several |
| `--section <SECTION>` | In this section |
| `-f`, `--filter <TEXT>` | Whose title contains this |
| `-g`, `--grep <TEXT>` | With a word that starts with this in their title, steps, or other text |
| `--ref <REF>` | With this reference, such as a Jira key |

```
testrail-arriba case list -p Acme --ref PROJ-123
testrail-arriba case list -p Acme --grep sso
```

Images in the text show as `[image: attachment 451]`, which `attachment download 451` fetches.

### milestone

| Command | Does |
|---------|------|
| `milestone list -p <PROJECT>` | Lists milestones with their sub-milestones, by `--active` or `--completed` |
| `milestone view <MILESTONE>` | Shows a milestone |

### plan

| Command | Does |
|---------|------|
| `plan list -p <PROJECT>` | Lists plans, newest first |
| `plan view <PLAN>` | Shows a plan with every run in it |

| Option of `list` | Only plans |
|------------------|------------|
| `-n`, `--name <TEXT>` | Whose name contains this |
| `-m`, `--milestone <MILESTONE>` | In this milestone |
| `--active`, `--completed` | That are open, or finished |

```
testrail-arriba plan list -p Acme --active --name "2.1"
```

### run

| Command | Does |
|---------|------|
| `run list -p <PROJECT>` | Lists the runs outside plans |
| `run list --plan <PLAN>` | Lists the runs inside a plan |
| `run view <RUN>` | Shows a run with its progress |

`run list` also takes `--active` and `--completed`.

### test

| Command | Does |
|---------|------|
| `test list <RUN>` | Lists a run's tests |
| `test list --plan <PLAN>` | Lists the tests of every run in a plan |
| `test view <TEST>` | Shows a test with its run, steps, and latest results: 5, or `-r` or `--results <N>` |

| Option of `list` | Only tests |
|------------------|------------|
| `-s`, `--status <STATUS>` | With this status, by name or ID. Can be repeated or comma-separated |
| `-c`, `--case <CASE>` | Of this case |

```
testrail-arriba test list R201 --status untested,retest
testrail-arriba test list --plan 15 --case C52            # one case on every platform
```

### status

| Command | Does |
|---------|------|
| `status list` | Lists the result statuses with their IDs, custom ones included |

### result

| Command | Does |
|---------|------|
| `result list --test <TEST>` | Lists a test's results |
| `result list --run <RUN>` | Lists a run's results, or with `--case <CASE>` those of one case |
| `result add --test <TEST> -s <STATUS>` | Adds a result to a test |
| `result add --run <RUN> --case <CASE> -s <STATUS>` | Adds it by run and case instead |

| Option of `add` | Does |
|-----------------|------|
| `-s`, `--status <STATUS>` | The outcome, such as `passed`, `failed`, `blocked`, or `retest` |
| `--comment <TEXT>` | The comment, in Markdown, or `--comment-file <FILE>` |
| `--steps <FILE>` | An outcome for [each step](#step-results), from a JSON file or `-` for stdin |
| `--step-image <N=FILE>` | A screenshot for step N. Can be repeated |
| `-a`, `--attach <FILE>` | A file to attach to the result. Can be repeated |
| `-e`, `--elapsed <TIME>` | Time spent, such as `1m 30s` |
| `--version <VERSION>` | The version tested |
| `-d`, `--defect <ID>` | A defect ID. Can be repeated or comma-separated |
| `--field <NAME=VALUE>` | A custom field. Can be repeated |
| `--raw` | Sends text as given, without converting Markdown or uploading images |
| `--dry-run` | Prints what would be sent, and sends nothing |

```
testrail-arriba result add --test T1001 -s failed -e "4m" --version 2.1.0 \
    --comment "Fails at step 2." --steps steps.json --attach console.log
```

A result cannot be edited once it is added, so try `--dry-run` first.

### attachment

| Command | Does |
|---------|------|
| `attachment list --run <RUN>` | Lists attachments |
| `attachment add <FILE>... --run <RUN>` | Attaches files, and prints each ID and the `src` to show it inline |
| `attachment download <ID>...` | Downloads attachments |
| `attachment download --run <RUN>` | Downloads every one |
| `attachment delete <ID>...` | Deletes attachments, after confirming |

| Command | Works on |
|---------|----------|
| `list`, `download` | `--run`, `--case`, `--test`, or `--plan` |
| `add` | `--run`, `--case`, `--result`, or `--plan` |

Downloads go to a `testrail-arriba` folder in the temp directory, or to `-o` or `--dir <DIR>`. Names
start with the attachment's ID, as in `451-image.png`, since pasted screenshots all share one name.

### api

```
testrail-arriba api <ENDPOINT> [OPTIONS]
```

| Option | Does |
|--------|------|
| `-d`, `--data <JSON>` | Sends this as a POST. `@FILE` reads a file, and `-` reads stdin |
| `-X`, `--method <METHOD>` | The HTTP method: POST with `--data`, or GET |

```
testrail-arriba api get_case_fields
testrail-arriba api 'get_cases/2&suite_id=1'
```

### auth

| Command | Does |
|---------|------|
| `auth login` | Checks an API key against the site, then stores it |
| `auth login --site <SITE> --email <EMAIL> --token` | Reads the key from stdin instead of asking |
| `auth status` | Shows the login in use |
| `auth token` | Prints the key, or with `--header` a header for `curl -H` |
| `auth logout` | Removes the stored login |

Create a key in TestRail under My Settings > API Keys. The login comes from the first of these that is
set:

| Variables | Login |
|-----------|-------|
| `TESTRAIL_URL`, `TESTRAIL_EMAIL`, `TESTRAIL_API_KEY` | This key. `TESTRAIL_PASSWORD` works in place of `TESTRAIL_API_KEY` |
| none | The one `auth login` stored: its key in the system's keyring, the rest in `~/.config/testrail-arriba/config.yml` |

```
op read "op://Private/TestRail/credential" | testrail-arriba auth login --site acme.testrail.io --email me@acme.com --token
```

### upgrade

| Command | Does |
|---------|------|
| `upgrade` | Installs the latest release, checked against GitHub's digest, and exports installed skills again |
| `upgrade --check` | Only says whether a newer release is out |

Set `GH_TOKEN` to lift GitHub's rate limit for anonymous calls.

## Options for every command

| Option | Does |
|--------|------|
| `--site <SITE>` | The TestRail site, as in `acme.testrail.io`, when several logins are stored |
| `--json` | Prints JSON |
| `-y`, `--yes` | Skips confirmation prompts |

## Step results

`result add --steps` reads a JSON array with one object per step, in the case's order:

```json
[
  {"status": "passed", "actual": "The page loaded with both fields.\n\n![](shots/step1.png)"},
  {"status": "failed", "actual": "Nothing happened after **Submit**.\n\n![](shots/step2.png)"}
]
```

| Field | Holds |
|-------|-------|
| `status` or `status_id` | A status name, as [`status list`](#status) shows them, or its ID |
| `actual` | What happened, in Markdown |
| `content` | The step. The case's own when left out |
| `expected` | The expected result. The case's own when left out |

- Markdown is converted to the HTML that TestRail shows.
- Local images are uploaded to the run once each, and shown after the text. Their paths are relative to
  the steps file.
- `--step-image 2=shot.png` adds a screenshot without editing the file.
- Text that starts with an HTML tag is sent as it is. `--raw` sends all of it as given.

## Use with Claude

`testrail-arriba --skill` prints a guide written for coding agents: the commands, how TestRail's
objects relate, and how step results are written in Markdown with inline screenshots. It always
describes the installed version.

The guide is a skill, served through the flags of the
[Skillflag](https://github.com/osolmaz/skillflag) convention:

| Command | Prints |
|---------|--------|
| `testrail-arriba --skill list` | Each skill's ID and summary, or with `--json` its version and digest too |
| `testrail-arriba --skill show <ID>` | One skill's `SKILL.md` |
| `testrail-arriba --skill export <ID>` | One skill's directory as a tar stream |

| Skill | Use |
|-------|-----|
| `testrail-arriba` | The guide to the commands, which `--skill` alone prints |

An agent reads a skill with `show`. To install one instead, unpack an export into the agent's
skills directory, or pipe it to a Skillflag installer:

```
mkdir -p ~/.claude/skills
testrail-arriba --skill export testrail-arriba | tar -x -C ~/.claude/skills
```

An installed copy does not follow the binary. `testrail-arriba upgrade` exports the skills under
`~/.claude/skills` again, and after any other upgrade, export them again yourself.

Add this line to `~/.claude/CLAUDE.md` so Claude Code reaches for `testrail-arriba` when a task
touches TestRail:

```
* Use `testrail-arriba` when interacting with TestRail, for plans, runs, tests, cases, attachments, and results with per-step outcomes and inline screenshots. Run `testrail-arriba --skill` for a guide to the commands.
```

## Development

```
cargo build --release
cargo test
```

## License

MIT
