#!/usr/bin/env bash
# check-small-work-threshold.sh — 작은 작업 기준의 수치와 기계적 치환 예외가 정의와 사본에서 같은지 대조한다
#
# 사용법: check-small-work-threshold.sh [정의 SKILL.md] [사본 CLAUDE.md]
# 종료 코드: 같으면 0, 수치가 다르거나 어느 한쪽에서 수치나 예외 문구를 정확히 한 번 찾지 못하면 1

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

once() { # once <파일> <라벨> <수치 문장의 ERE>
  [ "$(grep -oE "$3" "$1" | wc -l | tr -d ' ')" -eq 1 ] ||
    fail "$2 에 수치 문장이 정확히 한 번 있지 않다: $1"
}

owner=$(extract "$OWNER" "정의" '^description:.*at most ([0-9]+) files and at most ([0-9]+) added plus deleted lines.*$') || exit 1
copy=$(extract "$COPY" "사본" '^.*파일이 ([0-9]+)개 이하이고, 추가와 삭제를 더한 변경이 ([0-9]+)줄 이하.*$') || exit 1
once "$OWNER" "정의" 'at most [0-9]+ files and at most [0-9]+ added plus deleted lines' || exit 1
once "$COPY" "사본" '파일이 [0-9]+개 이하이고, 추가와 삭제를 더한 변경이 [0-9]+줄 이하' || exit 1

[ "$owner" = "$copy" ] ||
  fail "수치가 다르다 (파일 수 · 줄 수) — 정의 $owner / 사본 $copy. 정의에 맞춰 사본을 고친다"

OWNER_EXCEPTION='A mechanical find-and-replace has one rule that fixes the search string and its replacement; its occurrences that need no decision stay out of both counts, and those that need one are counted as usual. Afterwards, read the changed lines in the diff, search for the old string, and give a reason for each occurrence kept.'
COPY_EXCEPTION='    - **기계적 치환은 세지 않는다**: 찾을 문자열과 바꿀 문자열이 규칙 하나로 정해지고 바꿀 곳마다 판단이 필요 없는 치환은 파일 수와 줄 수에서 뺀다. 치환 뒤 바뀐 줄을 diff 로 보고, 옛 표현이 남은 곳이 없는지 검색으로 확인하고, 일부러 남긴 곳은 이유를 적는다. 판단이 필요한 곳이 섞이면 그 부분은 센다.'

[ "$(grep '^description:' "$OWNER" | grep -oF -- "$OWNER_EXCEPTION" | wc -l | tr -d ' ')" -eq 1 ] ||
  fail "기계적 치환 예외가 정의에 정확히 한 번 있지 않다: $OWNER — 문구를 바꿨으면 이 스크립트의 두 문구와 사본을 함께 고친다"
[ "$(grep -cxF -- "$COPY_EXCEPTION" "$COPY")" -eq 1 ] ||
  fail "기계적 치환 예외가 사본에 정확히 한 번 있지 않다: $COPY — 문구를 바꿨으면 이 스크립트의 두 문구와 정의를 함께 고친다"

echo "small work threshold: ok (files ${owner% *}, lines ${owner#* })"
