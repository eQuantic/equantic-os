# working-agreement Specification

## Purpose
How a change reaches `main` in this repository, and what every working session starts from: the
written rules, the checks that fail when they are broken, and the environment a session is given
before its first command.

## Requirements

### Requirement: One written working agreement for every agent

The repository SHALL carry its working agreement as a `## Workflow` section that is the same text in
`CLAUDE.md` and in `AGENTS.md`, and CI's `workflow-section` job SHALL fail when the two copies differ
or when either file lacks the section.

#### Scenario: One copy is edited alone

- **WHEN** a commit changes the Workflow section of `CLAUDE.md` and leaves `AGENTS.md` as it was
- **THEN** `scripts/check-workflow-section.sh` fails and prints the lines that differ

#### Scenario: A file loses the section

- **WHEN** either file no longer has a `## Workflow` heading, or has an empty one
- **THEN** the same script fails, naming the file

### Requirement: No attribution reaches a commit

The project's Claude Code settings SHALL disable every attribution Claude Code adds by default (the
commit trailer, the pull request footer and the session link), and CI's `commit-messages` job SHALL
fail when a commit message of a pull request or of `main` carries an assistant's co-authorship line,
a session link, a tool's signature line or a tool's leftover markup.

#### Scenario: A commit with an assistant's co-authorship line

- **WHEN** a pull request holds a commit whose message ends with a co-authorship line naming an
  assistant
- **THEN** `scripts/check-commit-messages.sh --event` fails, naming the commit and the line

#### Scenario: The guard still discriminates

- **WHEN** `scripts/check-commit-messages.sh --self-test` runs
- **THEN** every fixture meant to be refused is refused and every fixture meant to pass passes

### Requirement: Every issue is created whole on the board

An issue SHALL be created through `scripts/new-issue.py`, which creates it with its type, its parent
(every type but Epic), its points (1, 2, 3, 5, 8 or 13, unless created to be split) or, for an epic,
its priority, puts it on the eQuanticOS board (Project 18) and reads it back; a session's hook SHALL
refuse every other way of creating an issue in this repository.

#### Scenario: An issue without a parent

- **WHEN** `scripts/new-issue.py --type Task` runs without `--parent`
- **THEN** it creates nothing and names what the issue would lack

#### Scenario: A session creates an issue another way

- **WHEN** a session runs `gh issue create` against this repository
- **THEN** the `issues-are-born-whole` hook refuses the command and points to `scripts/new-issue.py`

### Requirement: A branch is named for its change

A session's hook SHALL refuse to create a branch of this repository whose name is not
`<type>/<slug>` with a type of `feat`, `fix`, `chore`, `refactor`, `docs`, `test`, `ci`, `perf` or
`build`.

#### Scenario: A tool's own prefix

- **WHEN** a session runs `git switch -c claude/some-change` in this repository
- **THEN** the `a-branch-is-named-for-its-change` hook refuses it, naming the convention

### Requirement: main takes a reviewed, green pull request only

`main` SHALL accept changes only through a pull request with one approving review and every required
CI job passed (`commit-messages`, `workflow-section`, `openspec`, `forge`, `roadmap`, `scripts`),
merged by squash; a direct push and a force push SHALL be refused. The owner's own pull requests
SHALL be approved by a workflow that runs from `main` and approves only when the author, the actor of
the event and every commit are the owner's account.

#### Scenario: A direct push

- **WHEN** a commit is pushed straight to `main`
- **THEN** GitHub refuses the push

#### Scenario: The owner's pull request

- **WHEN** the owner opens a pull request whose every commit is the owner's
- **THEN** `approve-owner-pull-requests.yml` approves its head
- **AND** a later push by anyone else is not approved by it

### Requirement: Specs move with the code

CI's `openspec` job SHALL validate every change and spec with the CLI version
`tools/openspec/package-lock.json` pins, strictly, and SHALL fail when there is nothing to validate.

#### Scenario: An invalid change

- **WHEN** a change under `openspec/changes/` has a requirement without a scenario
- **THEN** `scripts/check-openspec.sh` fails, naming the change and the problem

### Requirement: A session starts from the rules

The `SessionStart` hook SHALL put the pinned OpenSpec CLI on the session's PATH with telemetry off in
every session, and in a cloud container SHALL also set the owner's git identity
(`Edgar Mesquita <edgar@equantic.tech>`) with commit and tag signing off; when a step it is
responsible for fails, the person in the session SHALL be told.

#### Scenario: A local session

- **WHEN** a session starts on the owner's machine
- **THEN** the hook reports the OpenSpec version it put on PATH and leaves the git identity and
  Docker as the machine has them
