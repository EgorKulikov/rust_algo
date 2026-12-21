#!/usr/bin/env python3
"""Find a contest's end time on clist.by from an archive directory name.

Usage: contest_end.py [--from-json FILE] [--list [HOST]] "<YYYY.MM.DD or YYYY.MM> - <contest name>"

--list prints the clist candidates in the lookup window (optionally only those
whose resource contains HOST) instead of matching; useful when a judge names
its contests differently from the archive. Responses are cached for 15 minutes
under ~/.cache/commit-contests, and 429 (10 requests per minute) is retried.

Prints one JSON object:
  {"status": "ended" | "running" | "unknown", "event", "resource", "start", "end",
   "commit_at": "<end + 5 min, UTC ISO>", "seconds_until_commit": N, "reason": "..."}
For "DOJ - ..." names with no clist entry the doj.kr contest list and page are
read instead (resource "doj.kr (contest page, not clist)"); for AtCoder names the
atcoder.jp contest list/archive is read (resource "atcoder.jp (contest list, not clist)").
"status" is "unknown" when no clist entry matches well enough or the API is not
reachable; the caller decides what to do then.

Credentials (https://clist.by/api/v4/doc/, "API key available here"): environment
variables CLIST_USERNAME / CLIST_API_KEY, or lines `clist_user=...` and
`clist_key=...` in the repository's git-excluded creds.txt.
"""
import datetime as dt
import hashlib
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

GRACE = dt.timedelta(minutes=5)
API = "https://clist.by/api/v4/contest/"

# archive name keyword -> clist resource hosts (used only to weight matches)
RESOURCE_HINTS = {
    "atcoder": ["atcoder.jp"],
    "codeforces": ["codeforces.com"],
    "codechef": ["codechef.com"],
    "universal cup": ["ucup.ac", "contest.ucup.ac", "qoj.ac"],
    "eolymp": ["eolymp.com", "basecamp.eolymp.com"],
    "kattis": ["open.kattis.com"],
    "advent of code": ["adventofcode.com"],
    "yandex": ["contest.yandex.ru", "contest.yandex.com"],
    "toph": ["toph.co"],
    "luogu": ["luogu.com.cn"],
    "yukicoder": ["yukicoder.me"],
    "hackerrank": ["hackerrank.com"],
    "dmoj": ["dmoj.ca"],
    "leetcode": ["leetcode.com"],
}
NOISE = {"contest", "round", "the", "of", "and", "a", "an", "div", "rated", "till", "for", "beta", "stage", "cup"}


def fail(reason, **extra):
    out = {"status": "unknown", "reason": reason}
    out.update(extra)
    print(json.dumps(out))
    sys.exit(0)


def creds():
    user, key = os.environ.get("CLIST_USERNAME"), os.environ.get("CLIST_API_KEY")
    if user and key:
        return user, key
    d = os.getcwd()
    while True:
        p = os.path.join(d, "creds.txt")
        if os.path.isfile(p):
            vals = {}
            for line in open(p, encoding="utf-8"):
                if "=" in line:
                    k, v = line.split("=", 1)
                    vals[k.strip()] = v.strip()
            if vals.get("clist_user") and vals.get("clist_key"):
                return vals["clist_user"], vals["clist_key"]
            break
        parent = os.path.dirname(d)
        if parent == d:
            break
        d = parent
    return None, None


def parse_name(dirname):
    base = dirname.rstrip("/").split("/")[-1]
    m = re.match(r"^(\d{4})\.(\d{2})(?:\.(\d{2}))?\s*-\s*(.+)$", base)
    if not m:
        fail(f"cannot parse archive directory name {base!r}")
    year, month, day, name = int(m[1]), int(m[2]), m[3], m[4].strip()
    if day:
        start = dt.datetime(year, month, int(day), tzinfo=dt.timezone.utc)
        window = (start - dt.timedelta(days=2), start + dt.timedelta(days=2))
    else:
        start = dt.datetime(year, month, 1, tzinfo=dt.timezone.utc)
        nxt = dt.datetime(year + (month == 12), month % 12 + 1, 1, tzinfo=dt.timezone.utc)
        window = (start - dt.timedelta(days=1), nxt + dt.timedelta(days=1))
    return name, window


def tokens(s):
    return [t for t in re.findall(r"[a-z0-9]+", s.lower()) if t not in NOISE]


def cache_path(window):
    base = os.environ.get("XDG_CACHE_HOME") or os.path.join(os.path.expanduser("~"), ".cache")
    d = os.path.join(base, "commit-contests")
    os.makedirs(d, exist_ok=True)
    tag = hashlib.sha1(f"{window[0]}|{window[1]}".encode()).hexdigest()[:16]
    return os.path.join(d, f"clist-{tag}.json")


def get(url, user, key):
    req = urllib.request.Request(url, headers={"Authorization": f"ApiKey {user}:{key}", "User-Agent": "commit-contests"})
    for attempt in range(4):
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                return json.loads(r.read().decode("utf-8"))
        except urllib.error.HTTPError as e:
            if e.code != 429 or attempt == 3:
                raise
            time.sleep(20)


def fetch(window, user, key):
    cache = cache_path(window)
    if os.path.isfile(cache) and time.time() - os.path.getmtime(cache) < 15 * 60:
        return json.load(open(cache))
    params = {
        "start__gte": window[0].strftime("%Y-%m-%dT%H:%M:%S"),
        "start__lte": window[1].strftime("%Y-%m-%dT%H:%M:%S"),
        "limit": 500,
        "format": "json",
        "order_by": "start",
    }
    url = API + "?" + urllib.parse.urlencode(params)
    out = []
    for _ in range(4):  # follow pagination a few pages
        data = get(url, user, key)
        out.extend(data.get("objects", []))
        nxt = (data.get("meta") or {}).get("next")
        if not nxt:
            break
        url = urllib.parse.urljoin(API, nxt)
    json.dump(out, open(cache, "w"))
    return out


def score(name_tokens, hints, contest):
    ev = tokens(contest.get("event", ""))
    res = (contest.get("resource") or contest.get("host") or "")
    if isinstance(res, dict):
        res = res.get("name") or res.get("host") or ""
    if not ev:
        return 0.0
    common = set(name_tokens) & set(ev)
    s = len(common) / max(len(set(name_tokens)), 1)
    # every number in the archive name (round / contest id) must appear in the event
    nums = [t for t in name_tokens if t.isdigit()]
    if nums and not all(any(e.lstrip("0") == n.lstrip("0") for e in ev) for n in nums):
        return 0.0
    if hints:
        s += 0.3 if any(h in str(res) for h in hints) else -0.2
    return s


def parse_time(s):
    s = s.replace("Z", "+00:00")
    t = dt.datetime.fromisoformat(s)
    if t.tzinfo is None:
        t = t.replace(tzinfo=dt.timezone.utc)
    return t.astimezone(dt.timezone.utc)


DOJ_LIST = "https://doj.kr/en/contests"
DOJ_UA = {"User-Agent": "Mozilla/5.0"}


def doj_lookup(name, name_tokens):
    """Fallback for doj.kr, whose smaller (windowed, school) contests are not on clist:
    find the contest by name on the DOJ contest list and read the ISO start/end
    timestamps embedded in its page. Returns a clist-like dict or None."""
    import html as html_mod

    def get_page(url):
        req = urllib.request.Request(url, headers=DOJ_UA)
        with urllib.request.urlopen(req, timeout=30) as r:
            return r.read().decode("utf-8", "replace")

    want = set(t for t in name_tokens if t != "doj")
    if not want:
        return None
    page = get_page(DOJ_LIST)
    best, best_overlap = None, 0.0
    for m in re.finditer(r'<a[^>]+href="(/en/contests/[^"]+)"[^>]*>(.*?)</a>', page, re.S):
        title = html_mod.unescape(re.sub(r"<[^>]+>", "", m.group(2))).strip()
        have = set(tokens(title))
        if not have:
            continue
        overlap = len(want & have) / len(want | have)
        if overlap > best_overlap:
            best, best_overlap = (m.group(1), title), overlap
    if best is None or best_overlap < 0.6:
        return None
    href, title = best
    page = get_page("https://doj.kr" + href)
    # contest boundaries are whole minutes; other stamps on the page (creation times) are not
    stamps = sorted(set(re.findall(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:00(?:\.0+)?Z", page)))
    if len(stamps) < 2:
        return None
    return {"event": title, "resource": "doj.kr (contest page, not clist)", "start": stamps[0], "end": stamps[-1],
            "href": "https://doj.kr" + href}


ATCODER_PAGES = ["https://atcoder.jp/contests/?lang=en", "https://atcoder.jp/contests/archive?lang=en"]


def atcoder_lookup(name, name_tokens):
    """Fallback for atcoder.jp rounds missing from clist (Weekday Contest Beta):
    find the round in the current/upcoming list or the first archive page and
    read its JST start and duration. Returns a clist-like dict or None."""
    import html as html_mod

    want = set(t for t in name_tokens if t != "atcoder")
    if not want:
        return None
    # 1. the round's own page, when the slug follows from the name (awc0221, abc488, ...):
    #    the archive list hides unrated Weekday rounds, the contest page never does
    m = re.search(r"(weekday|beginner|regular|grand|heuristic) contest\s*(\d+)", name, re.I)
    if m:
        slug = {"weekday": "awc", "beginner": "abc", "regular": "arc", "grand": "agc", "heuristic": "ahc"}[m.group(1).lower()] + m.group(2)
        req = urllib.request.Request(f"https://atcoder.jp/contests/{slug}?lang=en", headers=DOJ_UA)
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                page = r.read().decode("utf-8", "replace")
        except urllib.error.HTTPError:
            page = ""
        times = re.findall(r"(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2})\+0900", page)
        title = re.search(r"<title>(.*?)</title>", page, re.S)
        if len(times) >= 2:
            jst = dt.timezone(dt.timedelta(hours=9))
            start = dt.datetime.strptime(times[0], "%Y-%m-%d %H:%M:%S").replace(tzinfo=jst)
            end = dt.datetime.strptime(times[1], "%Y-%m-%d %H:%M:%S").replace(tzinfo=jst)
            return {"event": html_mod.unescape(title.group(1).split(" - ")[0].strip()) if title else slug,
                    "resource": "atcoder.jp (contest page, not clist)", "start": start.isoformat(),
                    "end": end.isoformat(), "href": f"https://atcoder.jp/contests/{slug}"}
    # 2. otherwise the current/upcoming list and the first archive page
    best, best_overlap = None, 0.0
    for url in ATCODER_PAGES:
        req = urllib.request.Request(url, headers=DOJ_UA)
        with urllib.request.urlopen(req, timeout=30) as r:
            page = r.read().decode("utf-8", "replace")
        for row in re.findall(r"<tr>(.*?)</tr>", page, re.S):
            t = re.search(r"(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2})\+0900", row)
            a = re.search(r'href="/contests/([^"/?]+)"[^>]*>(.*?)</a>', row, re.S)
            d = re.search(r">\s*(\d{1,3}):(\d{2})\s*<", row)
            if not (t and a and d):
                continue
            title = html_mod.unescape(re.sub(r"<[^>]+>", "", a.group(2))).strip()
            have = set(tokens(title))
            if not have:
                continue
            overlap = len(want & have) / len(want | have)
            if overlap > best_overlap:
                start = dt.datetime.strptime(t.group(1), "%Y-%m-%d %H:%M:%S").replace(
                    tzinfo=dt.timezone(dt.timedelta(hours=9)))
                end = start + dt.timedelta(hours=int(d.group(1)), minutes=int(d.group(2)))
                best, best_overlap = {"event": title, "resource": "atcoder.jp (contest list, not clist)",
                                      "start": start.isoformat(), "end": end.isoformat(),
                                      "href": "https://atcoder.jp/contests/" + a.group(1)}, overlap
        if best_overlap >= 0.99:
            break
    return best if best_overlap >= 0.6 else None


def main():
    args = sys.argv[1:]
    from_json = None
    listing = None
    if args and args[0] == "--from-json":
        from_json, args = args[1], args[2:]
    if args and args[0] == "--list":
        listing = args[1].lower() if len(args) > 2 else ""
        args = args[2:] if len(args) > 2 else args[1:]
    if len(args) != 1:
        print(__doc__)
        sys.exit(2)
    name, window = parse_name(args[0])
    name_tokens = tokens(name)
    hints = [h for k, hs in RESOURCE_HINTS.items() if k in name.lower() for h in hs]
    if from_json:
        contests = json.load(open(from_json))
        contests = contests.get("objects", contests) if isinstance(contests, dict) else contests
    else:
        user, key = creds()
        if not user:
            fail("no clist credentials (set CLIST_USERNAME/CLIST_API_KEY or clist_user=/clist_key= in creds.txt)")
        try:
            contests = fetch(window, user, key)
        except Exception as e:  # network, auth, throttling
            fail(f"clist request failed: {e}")
    if listing is not None:
        for c in contests:
            res = c.get("resource")
            if isinstance(res, dict):
                res = res.get("name") or res.get("host")
            if listing in str(res).lower():
                print(f"{c.get('start')}  {c.get('end')}  {res}  {c.get('event')}")
        return
    now = dt.datetime.now(dt.timezone.utc)
    best, best_score = None, 0.0
    for c in contests:
        sc = score(name_tokens, hints, c)
        if sc <= 0:
            continue
        if sc > best_score:
            best, best_score = c, sc
        elif sc == best_score and best is not None:
            # Month-long events (Advent of Code) are listed per day, future
            # days included: prefer the latest entry that has already started,
            # so solved days are not held back by tomorrow's puzzle.
            started = parse_time(c["start"]) <= now
            best_started = parse_time(best["start"]) <= now
            if (started and not best_started) or (
                started == best_started and (c.get("start", "") > best.get("start", "")) == started
            ):
                best = c
    if best is None or best_score < 0.5:
        fallback = None
        site = {"doj": doj_lookup, "atcoder": atcoder_lookup}
        for key, lookup in site.items():
            if key in name_tokens:
                try:
                    fallback = lookup(name, name_tokens)
                except Exception as e:  # network or parsing trouble: stay "unknown"
                    fail(f"no matching contest on clist and the judge-site lookup failed: {e}", candidates=len(contests))
                break
        if fallback is None:
            fail("no matching contest on clist", candidates=len(contests), best=(best or {}).get("event"), score=round(best_score, 2))
        best, best_score = fallback, 1.0
    end = parse_time(best["end"])
    commit_at = end + GRACE
    res = best.get("resource")
    if isinstance(res, dict):
        res = res.get("name") or res.get("host")
    print(json.dumps({
        "status": "running" if now < commit_at else "ended",
        "event": best.get("event"),
        "resource": res,
        "start": parse_time(best["start"]).isoformat(),
        "end": end.isoformat(),
        "commit_at": commit_at.isoformat(),
        "seconds_until_commit": max(0, int((commit_at - now).total_seconds())),
        "score": round(best_score, 2),
        "href": best.get("href"),
    }))


if __name__ == "__main__":
    main()
