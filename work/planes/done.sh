#!/bin/sh
# done.sh <function of night_out.py> <message> <line for night.md>: checks a finished plane, takes it into planes/, commits and pushes it.
set -e; cd "$(dirname "$0")"; /tmp/v/bin/python -W ignore svg/night_out.py $1
python3 -I svg/small.py ready/*.svg
for f in ready/*.svg; do rsvg-convert -w 400 "$f" -o "${f%.svg}.check.png"; done
python3 -I check.py ready
cd ../..; python3 -I planes/index.py work/planes/ready
[ -z "$3" ] || python3 - "$3" <<'P'
import sys; p='work/planes/night.md'; s=open(p).read(); s=s.replace('\n## Not possible','- '+sys.argv[1]+'\n\n## Not possible',1).replace('\n\n- ','\n- '); open(p,'w').write(s)
P
git add planes; git add -f work/planes/night.md work/planes/done.sh work/planes/svg/*.py; git add -f work/planes/refs/logos work/planes/refs/free 2>/dev/null || true
git add -u planes work; git commit -qm "$2

Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EoKn3QWxunKryhMTYeiQx7"; for i in 1 2 3; do git push -q origin main && break; sleep 3; git pull -q --rebase origin main; done; git status -sb | head -3
