---
name: commit-contests
description: Commit uncommitted competitive-programming contests under archive/, one commit per contest, with message "(contest) &lt;name&gt;" — or, for the "Kattis" and "Library Checker" pseudo-contests, move into archive/&lt;judge&gt;/&lt;date&gt;/ and commit as "(archive) &lt;judge&gt;". Contests that are still running (per clist.by) are not pushed now but scheduled for 5 minutes after they end. Then push.
---

# Commit Contests

Ported from [the Claude skill](../../../.claude/skills/commit-contests/SKILL.md).
This skill applies only to this repository. Run commands from its root.

Use when the user wants to commit accumulated contest solutions sitting in
the working tree under `archive/`.

Solutions must not become public while the contest is still running, so
every regular contest is checked against clist.by first; a running contest is
committed and pushed by a timer 5 minutes after its end instead of now.

## Layout

Each contest lives at `archive/YYYY/MM/<date> - <contest name>/` and holds
one or more `.rs` files (one per problem). `<date>` is `YYYY.MM.DD`, or just
`YYYY.MM` for month-long events (Advent of Code). Contest name is everything
in the leaf directory after the `<date> - ` prefix. Example:

```
archive/2026/05/2026.05.18 - Educational Codeforces Round 190 (Rated for Div. 2)/
     a_.rs   b_.rs   c_.rs   ...
```

→ contest name: `Educational Codeforces Round 190 (Rated for Div. 2)`.

## Scripts (in this skill's `scripts/` directory, run from the repo root)

- `python3 .agents/skills/commit-contests/scripts/contest_end.py "<dir name>"`
  looks the contest up on clist.by (contests starting within ±2 days of the
  directory date, or within the month for `YYYY.MM` names; matched on name
  tokens, round numbers must agree) and prints one JSON line:
  `{"status": "ended"|"running"|"unknown", "event", "resource", "end",
  "commit_at", "seconds_until_commit", "reason"}`. `commit_at` is the end
  plus 5 minutes, UTC. Credentials: `clist_user=` and `clist_key=` lines in
  the repo's git-excluded `creds.txt` (or `CLIST_USERNAME`/`CLIST_API_KEY`);
  the key comes from https://clist.by/api/v4/doc/ ("API key available here").
- `sh .agents/skills/commit-contests/scripts/schedule_commit.sh "<commit_at>" "<dir>/" "(contest) <name>"`
  creates a `systemd --user` transient timer that runs `commit_now.sh` at
  that moment; prints the unit name. `commit_now.sh <repo> <dir> <msg>` does
  `git add -- <dir>`, `git commit -m <msg> -- <dir>` (only that directory,
  whatever else is staged), `git push`, and logs to
  `.git/commit-contests.log`; it exits quietly when there is nothing to commit.

## Procedure

1. **Find candidate contests.** Run:
   ```bash
   git status --short --untracked-files=all 2>/dev/null \
     | rg '^(\?\?|A | M) "?archive/[0-9]{4}/[0-9]{2}/' \
     | sed -E 's|^[A-Z? ]+ "?(archive/[0-9]{4}/[0-9]{2}/[^/]+/).*|\1|' \
     | sort -u
   ```
   This yields each candidate contest directory exactly once, whether its
   files are untracked or staged. Empty result → nothing to do; tell the
   user and stop. Names containing non-ASCII characters come out quoted and
   escaped (`"... Round #28 \342\200\224 Eolymp/"`); list the real directory
   with a glob (`ls -d "archive/2026/11/2026.11.15"*/`) before using it.

2. **Reset the index** so each contest commit can be staged in isolation:
   ```bash
   git reset --quiet
   ```
   This unstages everything but leaves the working tree untouched. Any
   non-contest changes that were previously staged stay in the working
   tree and will need re-staging by the user afterwards — mention this
   if `git status` shows tracked-file modifications.

3. **For each contest directory in order**, decide and act. Four cases:

   **a. Judge pool** — when `<name>` is exactly `Kattis` or
   `Library Checker`, the contents are loose problem solutions that
   belong in the long-lived `archive/<name>/` pool, organized by date. No
   end-time check. Move first, then commit with `(archive) <name>`:
   ```bash
   mkdir -p "archive/<name>"
   # Move into archive/<name>/<date>/ — `<date>` is the YYYY.MM.DD prefix
   # taken from the source directory name.
   git mv "archive/YYYY/MM/<date> - <name>" "archive/<name>/<date>"
   # If the source directory is untracked (not in the index), `git mv`
   # will refuse — fall back to a plain `mv` followed by `git add`:
   #   mv "archive/YYYY/MM/<date> - <name>" "archive/<name>/<date>"
   #   git add "archive/<name>/<date>/"
   git commit -m "(archive) <name>" --quiet
   ```

   **b. Manual Advent of Code day** — when `<name>` is exactly `Manual`
   and the directory holds only `day<N>.rs` files (plus, since 2026-12-11,
   the matching `day<N>.json` task files), these are Advent of Code
   solutions whose task was created by hand (group "Manual"). They belong in
   that month's `archive/YYYY/MM/YYYY.MM - Advent Of Code/` directory, next
   to the other days. Move the files there, remove the emptied `Manual`
   directory, and then treat the Advent Of Code directory as a regular
   contest (case c, check with `"YYYY.MM - Advent Of Code"`; the day's
   puzzle counts as ended once it has unlocked at 05:00 UTC):
   ```bash
   mkdir -p "archive/YYYY/MM/YYYY.MM - Advent Of Code"
   mv "archive/YYYY/MM/<date> - Manual/"day*.rs "archive/YYYY/MM/<date> - Manual/"day*.json "archive/YYYY/MM/YYYY.MM - Advent Of Code/"
   rmdir "archive/YYYY/MM/<date> - Manual"
   ```
   The json files hold the puzzle inputs, which Advent of Code asks not to
   redistribute; `.gitignore` excludes `archive/**/* - Advent Of Code/*.json`,
   so moving them keeps them locally without committing them. (Task json
   files of every other contest are committed together with the solutions.)
   A `Manual` directory with anything else in it is not covered by this
   rule: ask the user what it is instead of committing a contest called
   "Manual".

   **c. Regular contest, check its end time first:**
   ```bash
   python3 .agents/skills/commit-contests/scripts/contest_end.py "<date> - <name>"
   ```
   - `"status": "ended"` → stage in place and commit with `(contest) <name>`:
     ```bash
     git add "archive/YYYY/MM/<date> - <name>/"
     git commit -m "(contest) <name>" --quiet
     ```
   - `"status": "unknown"` means the end time is **not verified**, not that
     the contest is over. Commit anyway only when the judge runs short
     rounds that are certainly over by the time the archive step happens
     (Codeforces rounds that merely failed to match) and say so in the
     report with the `reason`. AtCoder Weekday Contest (Beta) rounds run
     20:00–21:00 JST (11:00–12:00 UTC) and have been archived while still
     running, so they are not "certainly over": the script reads their
     schedule from atcoder.jp when clist has no entry.
     For judges that run long windowed or open contests (DOJ, Eolymp
     Basecamp, Kattis-style open contests, anything called "Open Contest"
     or "Day N"), do **not** commit: the script already falls back to the
     judge's own site for `DOJ - ...` names; if that also fails, look the
     contest up on the judge's site yourself or ask the user. Publishing a
     running contest is the one outcome this skill exists to prevent (it
     happened once on 2026-12-14 with a windowed DOJ contest and had to be
     force-pushed away).
   - `"status": "running"` → do **not** commit it now. Schedule it:
     ```bash
     sh .agents/skills/commit-contests/scripts/schedule_commit.sh "<commit_at>" "archive/YYYY/MM/<date> - <name>/" "(contest) <name>"
     ```
     and report the event name, its end, and the scheduled time (UTC and
     the user's local time via `date -d "<commit_at>"`).

   Always quote paths — directory names contain spaces. The contest-name
   commit message uses the name verbatim, including any parenthetical
   suffix like `(Rated for Div. 2)`.

4. **Push** (only if something was committed now):
   ```bash
   git push
   ```

5. **Report.** Show the new commit hashes (one line each), the push output,
   and the scheduled commits with their times. Example:
   ```
   e6af61e (contest) GP of Wulin
   15fa402 (contest) Educational Codeforces Round 190 (Rated for Div. 2)
   84f1c20 (archive) Kattis
   scheduled: (contest) Advent Of Code at 2026-12-25 05:05 UTC (06:05 local), unit commit-contest-...
   ```
   Also point at the remaining tracked modifications that were left
   unstaged, if any.

## Notes and pitfalls

- **Never use `git add -A`** or `git add .` — those would sweep in
  unrelated changes (e.g., `Cargo.lock`, `config.toml`, in-progress edits
  in `algo_lib/`). Only the contest directory should be staged.
- **One contest per commit, always.** Even if the user has dozens of
  contests sitting in the working tree, each gets its own commit.
- The `archive/` tree is not part of the workspace (`Cargo.toml` only
  lists `algo_lib`, `main`, `tester`, `run`), so these commits won't
  affect the build. No need to run `cargo build` or tests.
- If a contest directory is empty (no `.rs` files), skip it and warn the
  user — that's almost certainly an accident.
- If the push fails (e.g., non-fast-forward), report the error and stop;
  don't attempt force-push.
- On WSL the schedule is a Windows scheduled task (`wsl.exe -d Ubuntu --
  /bin/sh .git/commit-contests/<unit>.sh`), which fires even if the WSL
  instance is down and deletes itself after running; elsewhere a
  `systemd --user` timer (those die with the WSL instance, which is why
  Windows tasks are preferred). Inspect with `powershell.exe -NoProfile
  -Command "Get-ScheduledTask -TaskName 'commit-contest-*' | Format-Table
  TaskName,State"`, cancel with `Unregister-ScheduledTask -TaskName '<unit>'
  -Confirm:$false`; `.git/commit-contests.log` records what ran. Whatever the
  backend, re-running this skill after the contest commits anything that was
  missed (the check then says `ended`), so a lost job costs nothing.
- clist.by allows 10 API requests per minute. `contest_end.py` caches each
  lookup window for 15 minutes under `~/.cache/commit-contests` and retries
  on 429, so a batch of contests is fine; a month-long window can take 2-3
  pages. `contest_end.py --list [host] "<dir name>"` prints the candidates
  in the window when a match looks wrong.
- Known coverage (2026-12): Codeforces, CodeChef, AtCoder ABC/ARC/AGC/AHC,
  Universal Cup, Eolymp Basecamp, SamCoding, Repovive, Advent of Code
  (listed per day) and the regular DOJ Beginner/Starter/Grand contests are
  on clist; AtCoder Weekday Contest (Beta) rounds are not, so for AtCoder
  names the script reads the round's JST start and duration from the
  atcoder.jp contest list or archive page (resource `atcoder.jp (contest
  list, not clist)`). DOJ's smaller contests (school exams, "Open Contest" mirrors, often
  windowed over a week) are not on clist: for `DOJ - ...` names the script
  reads the contest's start/end from doj.kr itself and reports resource
  `doj.kr (contest page, not clist)`.
