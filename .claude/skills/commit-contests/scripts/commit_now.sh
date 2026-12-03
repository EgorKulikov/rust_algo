#!/bin/sh
# commit_now.sh <repo> <archive dir> <commit message>
# Commits everything under <archive dir> (and only that) and pushes. Used both
# directly and from the timer created by schedule_commit.sh.
set -eu
repo=$1; dir=$2; msg=$3
log="$repo/.git/commit-contests.log"
cd "$repo"
echo "$(date -u '+%Y-%m-%d %H:%M:%S UTC') start: $dir" >> "$log"
git add -- "$dir"
if git diff --cached --quiet -- "$dir"; then
    echo "$(date -u '+%Y-%m-%d %H:%M:%S UTC') nothing to commit: $dir" >> "$log"
    exit 0
fi
git commit --quiet -m "$msg" -- "$dir" >> "$log" 2>&1
git push >> "$log" 2>&1
echo "$(date -u '+%Y-%m-%d %H:%M:%S UTC') done: $(git log --oneline -1)" >> "$log"
