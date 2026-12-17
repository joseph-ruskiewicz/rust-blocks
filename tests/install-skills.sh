#!/bin/sh
set -eu
base="$(cd "$(dirname "$0")/.." && pwd)/dist"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/skill-install.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
export HOME="$tmp" BASE="$base"
if [ "${1:-}" = live ]; then
    curl -fsSL https://topcoat-blocks.dev/install.sh -o install.sh
    cmp "$base/install.sh" install.sh
else
    cp "$base/install.sh" .
    cat > curl <<'SH'
#!/bin/sh
set -eu
while [ "$#" -gt 0 ]; do
    case "$1" in
        https://topcoat-blocks.dev/skills/*) src="$BASE/${1#https://topcoat-blocks.dev/}" ;;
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
(
    export HOME="$tmp/shared"
    mkdir "$HOME"
    dest="$HOME/.agents/skills/topcoat-blocks"
    link="$HOME/.claude/skills/topcoat-blocks"
    sh install.sh --global
    sh install.sh --global
    test "$(readlink "$link")" = "$dest"
    diff -r "$base/skills/topcoat-blocks" "$link"
    unlink "$link"
    sh install.sh --global
    unlink "$link"
    ln -s "$tmp/other" "$link"
    if sh install.sh --global --force; then exit 1; fi
    unlink "$link"
    mkdir "$link"
    if sh install.sh --global --force; then exit 1; fi
    test -d "$link" && test ! -L "$link"
)
sh install.sh claude pdf grid
sh install.sh agy topcoat-grid
diff -r "$base/skills/topcoat-blocks" .agents/skills/topcoat-blocks
sh install.sh codex
sh install.sh codex rust-blocks
sh install.sh codex all
test "$(sh install.sh --list)" = topcoat-blocks
for d in .agents .claude; do
    test "$(find "$d" -name SKILL.md | wc -l)" -eq 1
    diff -r "$base/skills/topcoat-blocks" "$d/skills/topcoat-blocks"
done
custom=.claude/skills/topcoat-blocks/references/grid.md
echo custom > "$custom"
if sh install.sh claude grid; then exit 1; fi
grep -qx custom "$custom"
sh install.sh --force claude
cmp "$custom" "$base/skills/topcoat-blocks/references/grid.md"
if sh install.sh codex ../x; then exit 1; fi
mkdir outside
mv .agents/skills/topcoat-blocks/references saved
ln -s "$tmp/outside" .agents/skills/topcoat-blocks/references
if sh install.sh --force agy pdf; then exit 1; fi
test ! -e outside/pdf.md
echo 'Installer verified for Claude Code, Codex and Antigravity CLI (agy)'
