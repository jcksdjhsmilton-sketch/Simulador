#!/usr/bin/env bash
# uso: status.sh NOME ESTADO  -> grava NOME.txt no branch ci-status
d=$(mktemp -d)
url="https://x-access-token:${GH_TOKEN}@github.com/${GITHUB_REPOSITORY}.git"
for t in 1 2 3 4 5; do
  rm -rf "$d"
  git clone -q --depth 1 -b ci-status "$url" "$d" 2>/dev/null || { git init -q "$d"; git -C "$d" checkout -q -b ci-status; git -C "$d" remote add origin "$url"; }
  {
    echo "$1: $2 | commit ${GITHUB_SHA::7} | $(date -u +%H:%M:%S)"
    if [ "$2" = failure ] || [ "$2" = cancelled ]; then
      grep -E -A6 "^error|ERROR|panicked|FAILED" log.txt 2>/dev/null | head -40
      echo ---
      tail -n 20 log.txt 2>/dev/null
    fi
  } > "$d/$1.txt"
  git -C "$d" add "$1.txt"
  git -C "$d" -c user.name=ci -c user.email=ci@users.noreply.github.com commit -qm "$1 $2" && git -C "$d" push -q origin ci-status && exit 0
  sleep 3
done
exit 1
