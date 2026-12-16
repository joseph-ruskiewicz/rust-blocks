#!/bin/sh
set -eu
base="$(cd "$(dirname "$0")/.." && pwd)/dist"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/skill-install.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
export HOME="$tmp" BASE="$base"
if [ "${1:-}" = live ]; then
    curl -fsSL https://rustblocks.dev/install.sh -o install.sh
    cmp "$base/install.sh" install.sh
else
    cp "$base/install.sh" .
    cat > curl <<'SH'
#!/bin/sh
set -eu
while [ "$#" -gt 0 ]; do
    case "$1" in
        https://rustblocks.dev/skills/*) src="$BASE/${1#https://rustblocks.dev/}" ;;
        -o) shift; cp "$src" "$1"; if [ "${BAD:-}" = yes ]; then echo broken >>"$1"; fi ;;
    esac
    shift
done
SH
    chmod +x curl
    export PATH="$tmp:$PATH"
    BAD=yes sh install.sh codex grid && exit 1
    test ! -d .agents
fi
sh install.sh claude pdf grid
sh install.sh gemini topcoat-grid
sh install.sh codex rust-blocks
cmp "$base/skills/topcoat-blocks/SKILL.md" .agents/skills/topcoat-blocks/SKILL.md
sh install.sh codex all
sh install.sh codex grid
for d in .agents .claude .gemini; do
    cmp "$base/skills/topcoat-grid/SKILL.md" "$d/skills/topcoat-grid/SKILL.md"
done
test "$(find .agents -name SKILL.md | wc -l)" -eq "$(sh install.sh --list | wc -l)"
echo custom > .claude/skills/topcoat-grid/SKILL.md
if sh install.sh claude grid; then exit 1; fi
grep -qx custom .claude/skills/topcoat-grid/SKILL.md
if sh install.sh codex ../x; then exit 1; fi
mkdir outside
ln -s "$tmp/outside" .gemini/skills/topcoat-pdf
if sh install.sh gemini pdf; then exit 1; fi
test ! -e outside/SKILL.md
echo 'Installer verified for Claude Code, Codex and Gemini CLI'
