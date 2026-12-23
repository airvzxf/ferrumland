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

# Like grep, but finding nothing is not an error. Any other error still is.
search() {
    "$@" || [ $? = 1 ]
}

# Without comments. An entry without a license is under the GPL, version 3.
text="$(sed -E 's,^\s*//.*,,' "$credits")"
licenses="$(grep -oP '\blicense:\s*"\K[^"]*' <<<"$text" | sort -u)"

# "GPL2" is only the font WenQuanYi Zen Hei, which has an exception to embed it.
accepted='Apache[ -]2\.0|MIT|BSD[ -][23].*|OFL.*|CC0.*|Public domain|CC[ -]BY(-SA)?[ -][0-9.]+|L?GPL[ -]?v?[23].*'
report "Licenses in $credits that are not in the accepted list of $0:" \
    "$(search grep -vxiE "$accepted" <<<"$licenses")"

report "Works in $credits that are only allowed in another game:" \
    "$(search grep -niE 'not be used in other games|only (be used )?in veloren' <<<"$text")"

# We could not show where 91 sounds of Veloren came from, and took them out.
authors="$(tr '\n' ' ' <<<"$text" | grep -oP '\bauthors:\s*\[[^]]*\]')"
report "Works of an unknown author in $credits:" \
    "$(search grep -iE '\[\s*\]|"\s*((unknown|anonymous|unattributed)[^"]*|n/?a|\?*)\s*"' <<<"$authors")"

report "Lines of $removed that are not a comment or a sha256 and a path:" \
    "$(search grep -vnE '^(#.*|[0-9a-f]{64}  [^ ].*)?$' "$removed")"

# By content, because a merge can bring them under another path.
report "Files that we took out and must not come back (see $removed):" \
    "$(search git grep --cached -F -f <(sed -nE 's/^([0-9a-f]{64}) .*/oid sha256:\1/p' "$removed") -- assets)"

# The search above reads the pointers of Git LFS, not the files themselves.
report "Sounds and models that are not in Git LFS:" \
    "$(search git grep --cached -L 'oid sha256:' -- 'assets/*.ogg' 'assets/*.vox')"

[ "$failed" = 0 ] || exit 1
echo "No files with a license that we do not accept."
