#!/bin/bash
# Fails when the game has a file with a license that CONTRIBUTING.md does not
# accept. A merge from Veloren can bring such files.
#
# It looks at what assets/credits.ron says and at the files that we took out
# (files-not-allowed.txt), so it cannot see a file that nobody credited.
#
# Take the file out together with its credits, and give the places that use it
# something else.
set -euo pipefail
export LC_ALL=C.UTF-8
cd "$(dirname "$0")/../.."
credits=assets/credits.ron
removed=.github/scripts/files-not-allowed.txt
failed=0

# Fails with a title when there are lines to show.
report() {
    if [ -n "$2" ]; then
        printf '%s\n%s\n\n' "$1" "$2"
        failed=1
    fi
}

# Without comments. An entry without a license is under the GPL, version 3.
text="$(sed -E 's,^\s*//.*,,' "$credits")"
licenses="$(grep -oP '^\s*license:\s*"\K[^"]*' <<<"$text" | sort -u)"

# "GPL2" is only the font WenQuanYi Zen Hei, which has an exception to embed it.
accepted='Apache[ -]2\.0|MIT|BSD[ -][23].*|OFL.*|CC0.*|Public domain|CC[ -]BY(-SA)?[ -][0-9.]+|L?GPL[ -]?v?[23].*'
report "Licenses in $credits that are not in the accepted list of $0:" \
    "$(grep -vxiE "$accepted" <<<"$licenses" || true)"

report "Works in $credits that are only allowed in another game:" \
    "$(grep -niE 'not be used in other games|only (be used )?in veloren' <<<"$text" || true)"

# Nobody can show where these sounds of Veloren come from. No more of them.
unknown="$(awk '/authors: \["Unknown"\]/ {on=1} on {print} on && /\],\s*$/ && !/authors/ {on=0}' <<<"$text" | grep -o '\.ogg"' | wc -l)"
if [ "$unknown" -gt 103 ]; then
    report "Sounds of an unknown author in $credits:" "$unknown, and there were 103"
fi

# By content, because a merge can bring them under another path.
report "Files that we took out because of their license:" \
    "$(git grep --cached -F -f <(sed -nE 's/^([0-9a-f]{64}) .*/oid sha256:\1/p' "$removed") -- assets || true)"

[ "$failed" = 0 ] || exit 1
echo "No files with a license that we do not accept."
