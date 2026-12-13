#!/usr/bin/env bash
# The Workflow section is the working agreement, and it lives twice: in CLAUDE.md, which Claude Code
# reads, and in AGENTS.md, which other agents read. Two copies drift unless something compares them,
# so this does: it fails when the two sections differ, and when either is missing or empty.
#
#   ./scripts/check-workflow-section.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"

# The section: from its "## Workflow" heading to the next level-2 heading or the end of the file,
# with fenced code skipped when looking for that next heading.
section() {
    awk '
        /^```/ { fence = !fence }
        !fence && /^## / { inside = ($0 == "## Workflow") }
        inside { print }
    ' "$1"
}

claude="$(section "$root/CLAUDE.md")"
agents="$(section "$root/AGENTS.md")"

for name in CLAUDE.md AGENTS.md; do
    text="$claude"; [ "$name" = AGENTS.md ] && text="$agents"
    if [ "$(printf '%s\n' "$text" | wc -l)" -lt 10 ]; then
        echo "$name has no Workflow section, or an empty one" >&2
        exit 1
    fi
done

if [ "$claude" != "$agents" ]; then
    echo "The Workflow sections of CLAUDE.md and AGENTS.md differ; change both in the same commit:" >&2
    diff <(printf '%s\n' "$claude") <(printf '%s\n' "$agents") >&2 || true
    exit 1
fi
echo "Workflow section: the same $(printf '%s\n' "$claude" | wc -l | tr -d ' ') lines in CLAUDE.md and AGENTS.md"
