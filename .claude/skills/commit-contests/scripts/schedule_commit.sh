#!/bin/sh
# schedule_commit.sh <commit_at ISO-8601 UTC> <archive dir> <commit message> [--dry-run]
# Creates a `systemd --user` transient timer that runs commit_now.sh at the
# given moment. Inspect with `systemctl --user list-timers 'commit-contest-*'`,
# cancel with `systemctl --user stop <unit>.timer`. The WSL instance must still
# be running at that time; re-running /commit-contests afterwards commits
# anything that was missed.
set -eu
when=$1; dir=$2; msg=$3; dry=${4:-}
repo=$(git rev-parse --show-toplevel)
here=$(cd "$(dirname "$0")" && pwd)
slug=$(printf '%s' "$dir" | tr -c 'A-Za-z0-9\n' '-' | sed 's/-\{2,\}/-/g; s/^-//; s/-$//' | cut -c1-60)
unit="commit-contest-$slug-$(date +%s)"
cal=$(date -u -d "$when" '+%Y-%m-%d %H:%M:%S UTC')
if [ "$dry" = "--dry-run" ]; then
    echo "would run: systemd-run --user --on-calendar=\"$cal\" --unit=$unit --collect sh $here/commit_now.sh \"$repo\" \"$dir\" \"$msg\""
    exit 0
fi
systemd-run --user --quiet --on-calendar="$cal" --unit="$unit" --collect \
    /bin/sh "$here/commit_now.sh" "$repo" "$dir" "$msg"
echo "scheduled $unit for $cal"
