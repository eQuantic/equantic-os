# Tasks

## 1. The board

- [x] 1.1 Create the eQuanticOS board (Project 18) from the structure of eQuantic.UI's, linked to this repository
- [x] 1.2 Port `scripts/new-issue.py`, `scripts/roadmap.py` and their modules to Project 18, with the files a tool writes in this repository left out of the measure of work; `scripts/roadmap_model_test.py` passes
- [x] 1.3 Seed the board from the wiki's Roadmap: five epics and their issues, this change's issue (#23) In progress

## 2. The written agreement

- [x] 2.1 `CLAUDE.md` with the rules of the build and the Workflow section; `AGENTS.md` with the same section
- [x] 2.2 `scripts/check-workflow-section.sh` passes on equal sections and fails on a one-word difference
- [x] 2.3 `GOVERNANCE.md`, `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `LICENSE` and `.github/FUNDING.yml`

## 3. The tools that hold it

- [x] 3.1 `.claude/settings.json` with every attribution off and the hooks registered
- [x] 3.2 The hooks: a branch is named for its change, issues are born whole (both self-tests pass), and the session start puts the pinned OpenSpec CLI on PATH (run locally: OpenSpec 1.13.2 on PATH)
- [x] 3.3 `scripts/check-commit-messages.sh`: its self-test passes, and a message with an assistant's co-authorship line is refused
- [x] 3.4 OpenSpec: the pinned CLI (`tools/openspec`), `scripts/openspec.sh`, `scripts/check-openspec.sh`, `openspec/config.yaml`, and the skills and commands it generates

## 4. GitHub

- [x] 4.1 `.github/workflows/ci.yml` (commit-messages, workflow-section, openspec, forge, roadmap, scripts) and `approve-owner-pull-requests.yml`
- [x] 4.2 The pull request template, the issue templates and Copilot's review instructions
- [ ] 4.3 CI green on this pull request, every job of the list above in its run
- [ ] 4.4 The ruleset on `main`: pull request with one approval, the six CI jobs, no direct push, no force push; squash merges taking the title and the commits' messages

## 5. Documentation

- [ ] 5.1 The wiki's Contributing page in all five languages, on the wiki branch `chore/adopt-the-working-agreement`, and Home's "For contributors" pointing to it
- [ ] 5.2 Archive this change before the merge (`openspec archive adopt-the-working-agreement --yes`)
