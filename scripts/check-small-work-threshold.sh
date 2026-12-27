#!/usr/bin/env bash
# check-small-work-threshold.sh — 작은 작업 기준의 정의와 사본이 같은 수치인지 대조한다
#
# 사용법: check-small-work-threshold.sh [정의 SKILL.md] [사본 CLAUDE.md]
# 종료 코드: 같으면 0, 다르거나 어느 한쪽에서 수치를 정확히 한 번 찾지 못하면 1

set -u

OWNER="${1:-plugins/atelier/skills/orchestrator/SKILL.md}"
COPY="${2:-plugins/atelier/templates/claude-md/CLAUDE.md}"

fail() {
  echo "[FAIL] 작은 작업 기준: $1" >&2
  exit 1
}

extract() { # extract <파일> <라벨> <파일 수와 줄 수를 \1 \2 로 잡는 sed 식>
  [ -f "$1" ] || fail "$2 파일이 없다: $1"
  found=$(sed -nE "s/$3/\\1 \\2/p" "$1")
  [ "$(printf '%s\n' "$found" | grep -cE '^[0-9]+ [0-9]+$')" -eq 1 ] ||
    fail "$2 에서 수치 문장을 정확히 한 번 찾지 못했다: $1"
  printf '%s\n' "$found"
}

owner=$(extract "$OWNER" "정의" '^description:.*at most ([0-9]+) files and at most ([0-9]+) added plus deleted lines.*$') || exit 1
copy=$(extract "$COPY" "사본" '^.*파일이 ([0-9]+)개 이하이고, 추가와 삭제를 더한 변경이 ([0-9]+)줄 이하.*$') || exit 1

[ "$owner" = "$copy" ] ||
  fail "수치가 다르다 (파일 수 · 줄 수) — 정의 $owner / 사본 $copy. 정의에 맞춰 사본을 고친다"

echo "small work threshold: ok (files ${owner% *}, lines ${owner#* })"
