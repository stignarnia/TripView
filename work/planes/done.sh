#!/bin/sh
# done.sh <file with functions> <function> <message> <line for night.md>: checks a finished plane, takes it into planes/, commits and pushes it. Two sessions may work at once: it pulls first.
set -e; cd "$(dirname "$0")"; export PYTHONDONTWRITEBYTECODE=1; /tmp/v/bin/python -W ignore svg/$1 $2
python3 -I svg/small.py ready/*.svg
for f in ready/*.svg; do rsvg-convert -w 400 "$f" -o "${f%.svg}.check.png"; done
for f in ready/like-*.svg; do [ -e "$f" ] && rm "${f%.svg}.check.png" && mkdir -p ready/like && cp "${f%.svg}.json" "$f" ready/like/; done
python3 -I check.py ready > /tmp/planes/check.txt || true; cat /tmp/planes/check.txt; if grep "too large\|has <\|not valid\|has data" /tmp/planes/check.txt || grep -v "^like-" /tmp/planes/check.txt | grep -v " ok$"; then echo "NOT TAKEN IN"; exit 1; fi
rm -rf ready/like; cd ../..; git pull -q --rebase --autostash origin main; python3 -I planes/index.py work/planes/ready
[ -z "$4" ] || python3 - "$4" <<'P'
import sys; p='work/planes/night.md'; s=open(p).read(); a,b=s.split('\n## Who does what',1); open(p,'w').write(a.rstrip()+'\n- '+sys.argv[1]+'\n\n## Who does what'+b)
P
git add planes; git add -f work/planes/night.md work/planes/done.sh work/planes/svg/*.py work/planes/refs/logos work/planes/refs/fonts
git commit -qm "$3

Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EoKn3QWxunKryhMTYeiQx7"
for i in 1 2 3; do   # The lists are merged line by line (.git/info/attributes: merge=union), and the index is written anew.
  git push -q origin main 2>/dev/null && break; git pull -q --rebase --autostash origin main; python3 -I planes/index.py; git diff --quiet planes || { git add planes; git commit -q --amend --no-edit; }
done; git status -sb | head -3
