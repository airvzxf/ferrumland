#!/usr/bin/env bash
# Looks at the server from outside: if the players can use it and, without
# SKIP_NIGHT=true, how its last night ended. It needs no secret. deploy/README.md,
# "Look at it from outside", explains it.
set -uo pipefail

accounts=auth.ferrumland.org
files=lfs.ferrumland.org
game=play.ferrumland.org
failed=0

bad() {
    echo "::error::$1"
    failed=1
}

# It tries for some minutes: a restart is not a problem.
get() {
    curl --silent --show-error --fail --max-time 20 --retry 4 --retry-delay 30 --retry-all-errors "$@"
}

# The game greets whoever connects.
game_answers() {
    grep -qaF VELOREN < <(timeout 20 bash -c "exec 3<>/dev/tcp/$game/14004 && head -c 8 <&3" 2>/dev/null)
}

get --output /dev/null "https://$accounts/ping" || bad "The accounts do not answer."

get --output /dev/null --data '{"operation": "download", "objects": []}' "https://$files/objects/batch" \
    || bad "The store of the LFS files does not answer."

for try in 1 2 3 4 5; do
    ! game_answers || break
    if ((try == 5)); then
        bad "The game does not answer."
    else
        sleep 30
    fi
done

# Caddy renews them when they have 30 days left.
for name in "$accounts" "$files"; do
    timeout 20 openssl s_client -connect "$name:443" -servername "$name" </dev/null 2>/dev/null \
        | openssl x509 -noout -checkend $((20 * 24 * 60 * 60)) >/dev/null \
        || bad "The certificate of $name ends in less than 20 days, or cannot be read."
done

if [[ "${SKIP_NIGHT:-}" != true ]]; then
    night="$(get "https://$files/last-night")"
    echo "Last night: ${night:-unknown}"
    read -r when result <<<"$night"
    if ! ended="$(date -d "${when:-unknown}" +%s 2>/dev/null)"; then
        bad "The server does not say how its last night ended."
    elif ((ended < $(date +%s) - 24 * 60 * 60)); then
        # The night starts at 10:00 UTC and this comes after it, so the line is of today.
        bad "The server has not finished a night since $when. See: ferrumland logs nightly"
    elif [[ "$result" != good ]]; then
        bad "Something was wrong at the end of the last night. See: ferrumland status"
    fi
fi

if ((failed)); then
    echo "If the machine is lost, nothing deletes its copies of the Drive: deploy/README.md says what to do before they are 13 days old."
else
    echo "All is well."
fi
exit "$failed"
