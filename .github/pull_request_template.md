<!--
Title: `emoji type: description`, in English — ✨ feat · 🐛 fix · 📝 docs · ♻️ refactor · ✅ test ·
🔧 chore · 👷 ci · ⚡ perf · 📦 build · 💄 style. A squash merge takes it as the commit subject.
The body is in English and carries no attribution: if a tool appended a "Generated with…" footer when
this pull request was created, delete it. The rules are the Workflow section of CLAUDE.md / AGENTS.md.
-->

Closes #

<!-- The issue on the board (https://github.com/orgs/eQuantic/projects/18) that this closes: a
     sub-issue of its epic or feature, with the right type. Create it first with
     scripts/new-issue.py if it does not exist. -->

## What

<!-- The change, in a few sentences. Say what is different for someone building or running the OS. -->

## Why

<!-- The defect, the measurement, or the milestone this answers. -->

## OpenSpec

<!-- The change under openspec/changes/<name>/ that proposed this, archived before the merge
     (`openspec archive <name> --yes`), and the capability spec it creates or modifies. A change with
     no behaviour change (a new recipe version, tooling, docs) says so. -->

## Proof

<!-- The proof is a boot. Name every image the change can reach and what `./eqos test <image>`
     printed: the PASS lines, the screen steps, the scenarios. A new check names how it was proved to
     fail (the wrong value it refused). A new source names how its sha256 was verified. -->

## Checklist

- [ ] `./eqos test <image>` passes for every image this change can reach, on this branch, and the Proof above names them
- [ ] Every new recipe pins its source by sha256 and says above `[source]` how the checksum was verified; every step that can drop something silently is followed by a check that fails the build
- [ ] `./scripts/check-openspec.sh` passes: a behaviour change has its OpenSpec change, archived before the merge
- [ ] CI's run named **CI** is green on this pull request
- [ ] The documentation changed with the behaviour: this repository's Markdown here, and the wiki pages in all five languages (English, Portuguese, Spanish, French and German), in one commit on a branch of the [wiki repository](https://github.com/eQuantic/equantic-os/wiki) named exactly like this pull request's branch, merged into the wiki's master when this merges; a milestone adds its Changelog entry
- [ ] The diff reviewed by its author before the PR opened (in Claude Code, `/code-review high`); every Copilot thread answered and resolved; a new round asked for (`gh pr edit <n> --add-reviewer @copilot`) only after a defect, and three rounds at most
- [ ] No key material in the diff: nothing from `out/keys/`, no private key in any form
