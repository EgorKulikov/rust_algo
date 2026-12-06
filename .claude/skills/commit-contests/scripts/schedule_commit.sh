#!/bin/sh
# schedule_commit.sh <commit_at ISO-8601 UTC> <archive dir> <commit message> [--dry-run]
#
# Schedules commit_now.sh for the given moment. On WSL a Windows scheduled task
# is used (it fires even when the WSL instance is down, and starts it), else a
# `systemd --user` transient timer. Each job is a small wrapper script in
# <repo>/.git/commit-contests/<unit>.sh so no quoting crosses the Windows side.
#
# Inspect:  powershell.exe -NoProfile -Command "Get-ScheduledTask -TaskName 'commit-contest-*' | Format-Table TaskName,State"
#           systemctl --user list-timers 'commit-contest-*'
# Cancel:   powershell.exe -NoProfile -Command "Unregister-ScheduledTask -TaskName '<unit>' -Confirm:\$false"
#           systemctl --user stop <unit>.timer
# Log:      <repo>/.git/commit-contests.log
set -eu
when=$1; dir=$2; msg=$3; dry=${4:-}
repo=$(git rev-parse --show-toplevel)
here=$(cd "$(dirname "$0")" && pwd)
slug=$(printf '%s' "$dir" | tr -c 'A-Za-z0-9\n' '-' | sed 's/-\{2,\}/-/g; s/^-//; s/-$//' | cut -c1-60)
unit="commit-contest-$slug-$(date +%s)"
utc=$(date -u -d "$when" '+%Y-%m-%dT%H:%M:%SZ')

# single-quote for /bin/sh
q() { printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"; }
jobdir="$repo/.git/commit-contests"
mkdir -p "$jobdir"
job="$jobdir/$unit.sh"

use_windows=0
if command -v wsl.exe >/dev/null 2>&1 && command -v powershell.exe >/dev/null 2>&1 && [ -r /proc/sys/fs/binfmt_misc/WSLInterop ]; then
    use_windows=1
fi

{
    echo '#!/bin/sh'
    echo "# scheduled $(date -u '+%Y-%m-%d %H:%M:%S UTC') for $utc"
    printf '/bin/sh %s %s %s %s\n' "$(q "$here/commit_now.sh")" "$(q "$repo")" "$(q "$dir")" "$(q "$msg")"
    if [ "$use_windows" = 1 ]; then
        # remove the one-off Windows task once it has run
        printf 'schtasks.exe /Delete /TN %s /F >/dev/null 2>&1 || true\n' "$(q "$unit")"
    fi
    printf 'rm -f %s\n' "$(q "$job")"
} > "$job"
chmod +x "$job"

if [ "$use_windows" = 1 ]; then
    distro=$(wsl.exe -l -q 2>/dev/null | tr -d '\r\0' | head -1)
    [ -n "$distro" ] || distro=Ubuntu
    ps_cmd="\$t = New-ScheduledTaskTrigger -Once -At ([DateTime]::Parse('$utc').ToLocalTime()); \
\$a = New-ScheduledTaskAction -Execute 'wsl.exe' -Argument '-d $distro -- /bin/sh $job'; \
\$s = New-ScheduledTaskSettingsSet -StartWhenAvailable -ExecutionTimeLimit (New-TimeSpan -Minutes 30); \
Register-ScheduledTask -TaskName '$unit' -Action \$a -Trigger \$t -Settings \$s -Force | Out-Null; \
(Get-ScheduledTask -TaskName '$unit' | Get-ScheduledTaskInfo).NextRunTime.ToString('yyyy-MM-dd HH:mm zzz')"
    if [ "$dry" = "--dry-run" ]; then
        echo "would register Windows task $unit running: $(cat "$job" | sed -n 3p)"
        echo "powershell: $ps_cmd"
        rm -f "$job"
        exit 0
    fi
    next=$(powershell.exe -NoProfile -Command "$ps_cmd" 2>&1 | tr -d '\r')
    echo "scheduled Windows task $unit for $utc (next run $next)"
else
    cal=$(date -u -d "$when" '+%Y-%m-%d %H:%M:%S UTC')
    if [ "$dry" = "--dry-run" ]; then
        echo "would run: systemd-run --user --on-calendar=\"$cal\" --unit=$unit --collect /bin/sh $job"
        rm -f "$job"
        exit 0
    fi
    systemd-run --user --quiet --on-calendar="$cal" --unit="$unit" --collect /bin/sh "$job"
    echo "scheduled systemd user timer $unit for $cal"
fi
