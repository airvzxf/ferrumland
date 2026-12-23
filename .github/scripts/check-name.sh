#!/bin/bash
# Fails when a text that the player may see says "Veloren" and is not in
# name-allowed.txt. A merge from Veloren can bring such texts.
#
# For each new line, choose one:
# - it speaks about this game: use `common_base::branding` instead;
# - it really speaks about Veloren, or the player never sees it: add the line,
#   as printed, to name-allowed.txt.
#
# `check-name.sh --list` prints every line found, allowed or not.
set -euo pipefail
export LC_ALL=C.UTF-8
cd "$(dirname "$0")/../.."
allowed=.github/scripts/name-allowed.txt

# Prints "path: text" for each line with the name, without comments and without
# the internal names, which stay as they are (crates, `veloren.core`, the WIT).
found() {
    git grep -Ii --no-color --no-line-number --no-column --full-name -e veloren -- \
        '*.rs' '*.ron' '*.html' '*.desktop' '*.xml' 'assets/voxygen/i18n/en/*.ftl' \
        ':!network/' ':!plugin/' ':!client/src/bin/' ':!common/state/src/plugin/' \
        ':!assets/credits.ron' ':(exclude,glob)**/examples/**' |
        perl -CSD -ne '
            chomp;
            my ($path, $text) = split /:/, $_, 2;
            my $shown = $text;
            if ($path =~ /\.ftl$/) { $shown =~ s/^\s*#.*//; }
            # clap prints the doc comments of these files in --help.
            elsif ($path =~ m{/cli\.rs$}) { $shown =~ s{(^|\s)//(?!/).*}{}; }
            else { $shown =~ s{(^|\s)//.*}{}; }
            next if $shown =~ /legacy_description/;
            $shown =~ s/\bveloren(-[a-z]|_|\.core\b|\.wit\b|::|:plugin\b)//g;
            next unless $shown =~ /\bveloren\b/i;
            $text =~ s/^\s+|\s+$//g;
            print "$path: $text\n";
        ' | sort
}

lines="$(found)"
if [ "${1:-}" = "--list" ]; then
    printf '%s\n' "$lines"
    exit
fi

new="$(comm -13 <(sort "$allowed") <(printf '%s\n' "$lines"))"
if [ -n "$new" ]; then
    echo "New texts with the name of Veloren (see the top of $0):"
    printf '%s\n' "$new"
    exit 1
fi
echo "No new texts with the name of Veloren."
