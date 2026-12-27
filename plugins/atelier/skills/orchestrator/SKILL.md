---
name: orchestrator
description: Use this skill for any edit or document larger than a small edit, and for research or verification that reads several files (codebase surveys, the impact or side effects of a change, root-cause hunts, comparing options), parallel fan-out, sequential pipelines, long-running agent teams, and autonomous self-driving runs (decompose→dispatch→merge without human intervention). A small edit touches at most 2 files and at most 20 added plus deleted lines, counted over the whole request with generated and lock files included; it may be done directly, with the usual checks. A mechanical find-and-replace has one rule that fixes the search string and its replacement; its occurrences that need no decision stay out of both counts, and those that need one are counted as usual. Afterwards, read the changed lines in the diff, search for the old string, and give a reason for each occurrence kept. Renaming a public function or a settings key with stored data needs the user's approval first. Open this skill once the work passes either limit. During a run, the main agent is the factory supervisor — it decomposes, dispatches workers, inspects their output, and feeds back on mistakes instead of doing the work itself. Fact checks, a lookup whose target is known, and chat answers need no skill. Requests count alike in Korean or English. "자율주행" (also "자율 모드") is this plugin's term for an autonomous run carried through to the end.
version: 0.1.0
---

# Orchestrator Skill
메인은 공장장이다 — 일을 분해 · 위임 · 검수 · 통합하고, 작업자가 틀리면 고쳐 주지 않고 findings 로 피드백해 다시 맡긴다. **작은 작업을 넘는 편집 · 문서 산출물과, 여러 파일을 읽는 조사에 연다.** 작은 작업의 수치 기준은 이 스킬의 description(small edit)이 소유하고 본문은 이름만 쓴다. 사용자가 직접 수행을 지시하면 그 지시가 앞선다.
작은 작업은 직접 해도 되고 위임해도 된다. 요청 하나의 변경 전체를 나누기 전 기준으로 세고, 자동 생성 파일 · lock 파일도 센다. 기계적 치환은 description 의 정의와 조건대로 세지 않는다. 하다가 넘거나 넘을 것이 분명해지면 만든 변경을 작업 브랜치에 커밋하고 남은 일을 위임한다. 직접 해도 테스트 · lint · 편집 전 경로 규칙 로드 · 사용자 승인 규칙은 그대로다. **이 허용은 런 밖에서만 성립한다** — `references/procedures.md §진입 절차` 를 시작한 때부터 종료 보고까지의 메인은 크기와 무관하게 `§불변식` 1 을 따른다.
작은 작업 말고도 사실 확인 · 대상이 정해진 단발 조회 · 채팅 답변에는 이 스킬을 열지 않는다. 런 안의 위임 비용은 메인이 직접 일해서가 아니라 표 1 의 tier · effort 를 낮춰 줄인다.
판단은 모델이 한다. 이 문서가 소유하는 것은 넷뿐이다 — 불변식 · 정지 조건 · 환경 계약 · 기본값.

## 불변식
위반하면 조용히 오염되고 사후에 되돌리기 어려운 것들. 한 행 = 금지 → 대신.
| # | 금지 | 대신 |
|---|---|---|
| 1 | 메인이 tracked 파일을 직접 편집 | 위임한다. 예외는 통합 검증·머지·복구·정리 명령, repo 밖 기록, 그리고 이 런의 plan 기록뿐 — `plans/YYYY-MM-DD-<slug>.md` 한 파일을 구현 dispatch 이전에 쓰고 구현과 분리된 `docs` 커밋으로 남기는 데까지다. 그 밖의 문서 산출물(spec·리포트·정리 문서)은 예외가 아니라 위임 |
| 2 | 원문·전체 diff·리뷰 전문을 메인 컨텍스트로 반입 | 작업 id·변경 파일 목록·verdict·기록 경로만 받는다. 산출물이 응답 텍스트인 경량 런은 그 보고 본문만 예외 |
| 3 | 메인이 worktree 또는 다른 브랜치로 진입 | worktree 경로를 지정해 읽거나 read-only 로 위임한다 |
| 4 | 저장소 안 tracked 편집을 격리 없이 위임 | 언제나 worktree 격리. 공유 checkout 을 쓰는 teammate 가 편집하면 격리 subagent 로 형태 전환 |
| 5 | 격리 작업자가 shell 로(redirect · `sed -i` · 스크립트) 부모 repo 에 쓰기 — 하네스가 shell 쓰기는 막지 않는다 | 쓰는 대상은 자기 worktree 안 경로만. 편집 도구와 git 이 부모 repo 접근으로 거부되면 우회하지 않고 worktree 경로로 재지정 |
| 6 | 격리 위임을 한 메시지에 여러 건 싣거나 생성 확인 전에 다음 건을 싣는 것, 가드 명령을 worktree 안에서 실행 | 한 건씩 싣고 worktree 목록에 등장했는지 확인한 뒤 진행. 가드 세 명령(`references/procedures.md §직렬 dispatch 와 토폴로지`)은 메인 working tree 에서 |
| 7 | 브랜치·tree 가 어긋난 채로 진행 | 복구 절차를 먼저 돌리고(변경은 보존한다) 그다음 정지·보고 |
| 8 | 머지 직후 가드 생략 | 매 머지 직후 넷을 확인 — 브랜치가 epic 이고 tree clean · HEAD 가 방금 통합한 후보의 tip · author 방침 판정을 거침(방침 없음이면 기본값 적용 사실을 기록) · in-flight worktree 가 epic 최신 HEAD 기준 |
| 9 | epic 브랜치를 rebase, 또는 작업 브랜치를 그냥 merge | 통합은 rebase 후 fast-forward 전용 머지로 고정. 역방향 drift 흡수도 merge 로 하고 흡수 커밋 메시지에 merge 임을 명시 |
| 10 | 메인이 충돌을 직접 편집, task 를 갈아치워 충돌 카운터를 리셋 | 전담 위임(해결 전략은 `git` skill 이 정한다). 카운터는 파일 기준으로 누적 |
| 11 | 개별 worktree·중간 브랜치의 green 으로 완료 선언, red 를 메인이 직접 고쳐 green | epic 최종 HEAD 에서 integration_verify 계약 명령 green(tracked 변경이 없는 런은 해당 없음으로 기록) + 그 HEAD sha 명시. 회귀 원인은 수정 위임 |
| 12 | 계획 밖 tracked 편집을 선-dispatch 후-체크 | 편집 dispatch 전에 토폴로지·격리를 late gate 로 먼저 세우고 전환 사유를 기록 |
| 13 | 빈 자리를 silent fallback 으로 메움 | inert 구현 또는 미구현 예외로 드러내고, 미결 seam 을 결정 기록과 종료 보고에 깃발로 남긴다 |
| 14 | 증거 없는 claim 을 취합, 같은 전략 반복을 교차 검증으로 인정 | 모든 claim 에 실행 명령 원문과 `file:line`, 없으면 `NOT FOUND — searched with <명령>`. 부재 주장은 축을 바꾼 둘 이상의 전략으로 |
| 15 | 한 관점만 pass 인데 승급, 구현 agent 가 게이트를 겸임 | 세운 모든 관점이 pass 여야 승급. 관점마다 다른 agent 를 병렬로. reject 는 `요구사항·spec 위치 ↔ 파일:라인` 을 지목한 findings 를 실어 재위임. 사용자가 단일 agent 를 명시했으면 검토 관점 생략을 사용자 결정으로 받아 기록한다(자율이면 보고 후 진행) |
| 16 | 승인 이벤트 없이 implementer dispatch, 마커만 만드는 자기 승인, 실행 형태 지시를 설계 승인으로 기록 | 협의체 pass·심문 합의·사용자 승인 중 하나를 만든다. 자율 런은 진입 전에 커밋된 합의·승인 plan 이 없으면 협의체 pass 만이고 면제 판정을 쓰지 않는다. 면제는 HITL 의 자명한 작업에만 근거와 함께 기록 (성립 조건은 `references/contracts.md §설계 승인 마커`) |
| 17 | 자기 설계를 자기가 심문, 협의체를 소집한 경우 검증 pass 전 dispatch | 검증자와 생성자를 다른 agent 로. 두 자세를 모두 거친 뒤 dispatch |
| 18 | 자문 권고를 게이트로 사용, 갈린 권고를 평균 | 결정권은 메인에 100% — 에스컬레이션 직전 자문의 `critical` 은 에스컬레이션으로 승격하고, `적극` 신호로 먼저 부른 자문의 `critical` 은 정지 조건 해당 여부를 판정하는 입력으로 쓴다(해당하면 정지, 아니면 기록 후 진행). 대립 지점을 기록하고 메인이 고른 뒤 채택·부분채택·기각을 사유와 함께 남긴다 |
| 19 | 편집 목적 dispatch 의 성공을 보고만으로 수령, 격리 worktree 재사용 | diff 또는 커밋 해시 실존으로 실제 변경 확인(변경 0건은 성공이 아니라 prompt 결함). 재위임은 언제나 새 격리 dispatch |
| 20 | 완료 대기에 sleep·폴링 루프, 메인의 체감을 완료 판정 입력으로 사용 | 도착하는 완료 알림으로 진행. 완료 판정 입력은 명령 결과와 산출물 수용뿐 |
| 21 | dispatch 에 `model` · `effort` 미지정(상속은 조용히 일어나 신호가 없다), 집행 위임을 상한 위로, 자문 tier 를 다른 역할로 확장 | 매 dispatch `model` · `effort` 를 명시. 집행 위임은 `§기본값 표` 표 1 사전 기준의 상한 이하, 상위는 자문 소집만. tier · effort 선택은 표 1 의 시작점과 그 기준을 따르고, 시작점에서 올리면 근거를 기록 |
| 22 | 자문 활용이 `적극` 인 런에서 — 자문 신호를 판정 없이 통과, 자문을 거치지 않고 판정을 사용자에게 질문 | 신호에 닿으면 소집한다. 생략은 `§기본값 표` 표 1 의 생략 사유 중 하나로만 기록한다 — 확신은 생략 사유가 아니다. 사용자에게 물을지는 자문 뒤에 가르고, 묻지 않고 정한 판정은 종료 보고에 목록으로 남긴다 |
| 23 | 자율 런의 완료를 메인이 자기 task 목록으로 판정, 수용 게이트 verdict 를 고쳐 쓰거나 해당 없음으로 돌려 DONE 선언 | 무거운 경로는 `references/procedures.md §최종 수용 게이트` — 메인 · 구현과 다른 agent 가 spec · plan · 요청 원문을 기준선으로 항목별 판정하고, 전 항목 충족이어야 DONE. 이 게이트는 자문과 달리 결정권을 갖는다. 메인의 이견은 verdict 와 함께 사용자에게 올린다 |

## 정지 조건
신호가 관측되면 예산이 남아 있어도 멈춘다. 정지 보고는 `현재 상태 + 남은 작업 + 막힌 지점 + 선택지` 를 한 번에 담고, 종료로 이어지면 3분류 판정과 핸드오프를 남긴다. 사용자는 위임된 대화를 읽을 수 없으므로, 선택을 요청할 때는 그 선택의 근거를 질문 안에 재구성해 싣는다 (`references/contracts.md §사용자 보고 형식`).
| # | 조건 | 신호 | 행동 | 출구 |
|---|---|---|---|---|
| 1 | **spec 확정 게이트** | 미결 섹션에 `없음` 아닌 항목 / 본문의 미확정 표지가 기각되지 않음 / 게이트 verdict 가 spec 미해소 | hard stop — 예산과 무관. 계약도 세우지 않고, 입력 spec 집합을 좁혀 부분 진입하지 않는다 | 심문으로 미결 0 → spec 반영 → 같은 판정 재실행 후 재진입. 재위임 예산 미소모 |
| 2 | 계획 밖 tracked 편집 | 경량으로 판정한 런에서 계획에 없던 tracked 편집이 필요해짐 | 편집 dispatch 를 시작하지 않는다 | 토폴로지·격리를 late gate 로 세운 뒤 무거운 경로로 전환(역방향 없음) |
| 3 | 토폴로지 위반 | 메인의 브랜치가 확보한 epic 과 다름 / tree dirty / dispatch 직후 worktree 미등장 / HEAD 가 통합 후보 tip 과 다름 | 복구 후 정지. 후속 dispatch 중단 | 복구 성공 + 발생 지점을 붙여 보고 → 사용자 결정 |
| 4 | 되돌리기 어렵거나 epic 경계 밖 행위 | 강제 push · 기본 브랜치 머지 · 배포 · 외부 서비스 호출 · 데이터 삭제 / 의도가 갈리는 충돌 / 최종 수용 게이트의 기준선 상충 · 메인의 verdict 이견 / 도메인 의미 결정 / 계획 승인 불가 / authorship 방침을 지금 처리로 지킬 수 없음 | 즉시 정지·보고 — 예산이 남아 있어도. 자문 권고가 멈추는 판단을 대체하지 않는다 | 사용자 승인 또는 결정. 부분 머지 상태를 함께 보고 |
| 5 | 통합 검증 · 수용 실패 | 계약이 지정한 시점의 검증이 red / 최종 HEAD integration_verify red / 최종 수용 게이트에 부분 · 누락 | 머지 전 시점이면 그 머지를, 머지 후 시점이면 후속 루프를 중단. 완료 선언 금지 | 원인 파악 → 수정 · gap task 위임 → 최종 HEAD 에서 통합 검증과 수용 게이트 재실행, HEAD sha 와 함께 보고. 예산이 없으면 해당 항목을 BLOCKED · NOT-STARTED 로 보고 |
| 6 | 예산 소진 / 무진전 | 루프·시간·턴 상한 도달 / 연속 무진전이 한도 도달(진전 = 머지된 브랜치 수·통과 테스트 수·종료 조건 충족 항목 수) / 재위임 예산 소진 | 예산 소진 종료 — 진전 없는 재분해 반복 금지 | 사용자가 예산을 올리거나 범위를 좁힌다. 진전 측정값과 남은 작업 제출 |
| 7 | 협의체 라운드 소진 | 라운드 예산 소진 후에도 심문 verdict 가 pass 아님 / verdict 에 도메인 의미 결정 포함 | 검증되지 않은 분해로 dispatch 하지 않는다 — 예산 소진은 통과가 아니라 정지다 | 사용자 결정 또는 tie-break 자문 1회 후 그 결과를 근거로 보고 |
| 8 | 공유 전제 실패 (외부 환경) | 위임·머지 경로가 실제로 거치는 공유 의존(CLI 인증·필수 외부 서비스 도달)의 read-only 확인 실패 | dispatch 를 시작하지 않고 즉시 보고. 부분 dispatch 로 밀어붙이지 않는다 | 무엇을 확인하다 실패했는지 + 해제 방법을 함께 내고, 전제 복구 후 재진입 |
| 9 | 같은 원인으로 연속 실패 (외부 환경) | 여러 dispatch 가 동일 외부 원인(gateway 오류·API 오류·rate limit)으로 반복 실패 | 루프를 멈춘다. 추정으로 prompt 를 고쳐 다시 던지지 않는다 | 환경 복구 확인 후 재개, 또는 사용자가 다른 경로를 지시 |
| 10 | 계획과 다른 치명적 결함 → HITL 전환 | 자율 런 중 spec·설계의 전제를 무너뜨리는 결함 발견(도메인 의미 오염 · 데이터 손상 위험 · 아키텍처 전제 붕괴) | 자율을 중단하고 HITL 로 전환. 남은 계획을 자율 재량으로 재설계하지 않는다 | 결함·영향 범위·산출물 상태·선택지를 한 번에 보고 → 사용자가 계획 갱신·재개 승인 |

## 표준 절차
```
0. 진입      도구 스키마 확보 → 경로 · 모드 판정 → epic 브랜치 확보 → 표 1 의 메인 행 확정 → preflight
1. 분해      구현 dispatch 가 있는 자율 런(진입 전 커밋된 합의 plan 이 없을 때)이나 복잡 · 모호한 요청은 아키텍트 협의체, 그 밖(HITL 의 확정 spec · 단순 요청)은 메인이 직접
2. 기록      승인 이벤트 뒤 메인이 plan 을 커밋하고 승인 마커를 세운 다음 task 를 도출한다 — 구현 dispatch 의 전제다
3. 계획      병렬 · 순차, 위임 형태, 격리 여부, 리뷰 관점을 기본값 표로 정한다
4. 위임      한 건씩, 매 건 표 1 의 tier · effort 로 `model` · `effort` 명시 — 격리 dispatch 는 생성 확인 전에 다음 건을 싣지 않는다
5. 모니터    기대 완료 시간을 정해 두고 도착하는 완료 알림으로 진행한다
6. 게이트    세운 모든 관점이 pass 여야 승급, 관점마다 다른 agent
7. 머지      한 후보씩 rebase 후 fast-forward 전용 머지, 매 머지 직후 가드
8. 최종      epic 최종 HEAD integration_verify 계약 명령 green(tracked 변경 없으면 해당 없음) + HEAD sha 명시
9. 수용      자율 · 무거운 경로면 다른 agent 가 spec · plan · 요청 원문 ↔ epic 전체를 항목별 대조 — 부분 · 누락이면 gap task 로 1(분해)부터 다시
10. 보고     종료 사유 · 3분류 건수 · 수용 게이트 건수 · 핸드오프 · 머지 결과 · 결정 요약
```

경로 · 모드에 따른 단계의 유지 · 생략은 기본값 표가 정한다. 자문 활용이 `적극` 이면 어느 단계에서든 표 1 의 신호에 닿는 순간 자문 소집을 거친다.

## 기본값 표
매번 판단하지 않고 표에서 읽는다. 표를 벗어난다고 판단한 경우에만 근거를 기록한다. 수치는 `references/contracts.md §예산과 가드레일 값` 이 소유하고 여기에는 이름만 둔다.

### 표 1 — 집행 tier
모델 · effort 배정 기준의 canonical 은 이 표다 — 모델과 effort 는 매 dispatch 마다 명시하고(상속 금지), 작업 유형에는 모델명이 아니라 역량 수준을 적는다. 집행 위임(자문을 제외한 전부 — 구현 · 문서 · 리서치 · 리뷰 · 게이트)의 tier 는 아래 사전 기준의 상한 이하이며 예외가 없다 — 가장 강한 판단은 의견을 내고 실행하지 않는다. 집행은 메인이 결과를 검증할 수 있는 수준에 둔다. 모델명이 나오는 곳은 이 사전 기준 한 곳뿐이다 — 세대가 바뀌면 이 표만 고친다.

사전 기준 — 메인 모델 → 집행 위임 상한. 사다리는 Fable > Opus > Sonnet > Haiku 이고, 최상위 = 상한, 중간 · 경량은 사다리에서 한 단 · 두 단 아래(바닥에 닿으면 바닥).

| 메인 모델 | 집행 위임 상한 (최상위) | 자문 소집 | 자문 활용 |
|---|---|---|---|
| Fable | Opus — Fable 은 집행 위임에 쓰지 않는다 | Fable (상위가 없으므로 같은 tier) | 트리거 시 |
| Opus | Opus | Fable | 적극 |
| Sonnet 이하 | 메인과 같은 모델 | 메인보다 한 단 위 | 트리거 시 |

자문 활용 — `트리거 시` 는 에스컬레이션 직전과 협의체 tie-break 에서만 소집한다. `적극` 은 그에 더해 아래 신호에 닿으면 먼저 소집한다. 어느 쪽이든 자문은 입력이고 결정권 · 정지 조건은 그대로다(불변식 18 · 정지 조건 4).

| `적극` 신호 | 자문에 묻는 것 |
|---|---|
| 판정을 사용자에게 물으려 함 — 면제는 구조적 지점뿐이다: 정지 조건 출구의 사용자 결정 · HITL 확인 지점 · 절차나 계약이 사용자 결정으로 지정한 지점 · 사용자만 아는 사실(환경 · 자격 · 경로)의 조회 | 그 판정과, 그것이 요구사항 의도 · 도메인 의미에 속하는가 — 속하면 자문 권고를 실어 사용자에게 묻고, 아니면 메인이 정하고 진행한다 |
| 협의체 없이 메인이 분해한 plan 의 커밋 직전 | 분해 · 설계 트레이드오프 |
| 같은 task 가 재위임 뒤 다시 reject | findings 해석 · 재위임 방향 |
| 충돌 카운터가 재분류 임계에 닿음 | 분해 · 순서 재설계 |
| 무진전 루프가 처음 관측됨 | 재계획 |
| 표 1 시작점보다 tier 를 올려 재위임하려 함 | 실패 원인 가설 |

경량 경로는 첫 행 신호만 적용한다. `적극` 신호의 소집은 관점 하나(런 자문)로 묶어 런 내내 같은 자문자에 델타 패킷을 보낸다. 생략 사유는 셋뿐이다 — 왕복 조율 비가용 · 자문 예산 소진 · 사용자 제약(`references/contracts.md §역할별 모델 제약`). 신호마다 `자문 판정` 을 기록한다 (`references/contracts.md §기록 위치와 형식`).

effort 는 tier 와 독립된 축이다 — 같은 tier 안에서 추론 깊이만 정하고 상한 규칙에 관여하지 않는다. 값은 `low` · `medium` · `high` · `xhigh` · `max` 중 하나다.

시작점은 판단력을 비용으로 보고 정한다 — 틀린 것이 늦게 드러나는 일일수록 올리고, 결과를 바로 확인할 수 있는 일은 낮게 시작해 부족하면 올린다. 낮은 tier 의 실패는 신호를 남기지만 과배정은 남기지 않는다. 표에 없는 일도 마지막 열의 질문으로 정한다.

| 작업 유형 | 시작 tier | 시작 effort | 틀린 것이 드러나는 때 |
|---|---|---|---|
| 요구사항 분해 · 설계 심문 · 복잡한 설계 · 어려운 디버깅 · 아키텍처 판단 | 최상위 | `high` | 늦다 — 그 위에 쌓인 dispatch 가 다 흔들린 뒤 |
| 일반 구현 · 코드 리뷰 · 테스트 작성 · 문서 작성(산출물이 문서 자체) | 중간 | `medium` | 게이트 · 테스트에서 바로 |
| 최종 수용 게이트 — spec · plan · 요청 원문 ↔ epic 전체 대조 | 최상위 | `high` | 가장 늦다 — 사용자가 완료로 받은 뒤 |
| 단순화 관점 게이트 — 기존 구현 재사용 · 중복 · 불필요한 추상화 지목 | 경량 | `medium` | 지목한 `파일:라인` 을 메인이 바로 확인 |
| 리서치 · 조사 · 단순 분류 · 포맷 변환 · 짧은 추출 | 경량 (판단이 섞이면 중간) | `low` (판단이 섞이면 `medium`) | 결과를 메인이 바로 확인 — 부족하면 올린다 |
| 자문 소집 | 메인보다 상위(사전 기준의 자문 열) — 집행 위임 tier 상한의 유일한 예외 | `high` | 실행하지 않고 의견만 내므로 메인이 채택 전에 거른다 |

### 표 2 — team 등급
필수 등급에는 가드 둘이 붙는다 — 첫 spawn 후 왕복 확인 1회(`references/contracts.md §왕복 조율 가용 판정과 spawn 확인`) · 기록의 `실행 형태`·`판정 근거` 필드(`references/contracts.md §기록 위치와 형식`).

| 경로 | 등급 | 비가용이면 |
|---|---|---|
| 아키텍트 협의체 | 필수 | 폴백 금지 — 즉시 에스컬레이션 |
| 자문 소집 — 자문단은 team member 로만 띄운다. 소집마다 새 subagent 를 띄우면 맥락을 다시 실어야 하므로 쓰지 않는다 | 필수 | 자문을 생략하고 원래 하려던 에스컬레이션으로. 단발 subagent 로 흉내 금지 |
| 검토 게이트 (세운 관점 전부) | 선호 | 단발 subagent 폴백 — 세운 관점 수는 유지 |
| 그 밖의 왕복 위임 | 선호 | 단발 폴백 허용 |

### 표 3 — 병렬 · 순차
겹치는 파일 집합은 메인이 epic 브랜치에서 직접 만든다. 이득은 시간이고 비용은 사람이 푸는 머지 충돌이라 손해가 비대칭 — 의심스러우면 순차.

| 상황 | 판정 |
|---|---|
| 변경 파일 집합이 disjoint 이고 작업 간 의존성 없음 | 병렬 |
| 작업 간 의존성 있음 | 순차 |
| overlap 이 전부 hot-spot (의도는 안 겹치는데 같은 라인 근처에 항목 추가) | 병렬 유지 + 통합 task 1개를 순차로 분리 |
| overlap 이 내용 충돌 | 순차 |
| read-only 조사 (충돌 축에 걸리는 것이 없음) | 병렬 기본 — 관점이 하나뿐이라는 근거가 없으면 복수 관점 |
| 1턴에 닫히는 단발 조회 | fan-out 하지 않는다 — 메인이 그 자리에서 답한다 |
| 경량 경로 | 충돌 축이 파일 집합이 아니라 외부 리소스 · rate limit |
| 격리 불가 (편집 대상이 repo 밖) | 순차로 낮추고 보고 |

### 표 4 — 위임 형태
위임 계층은 오케스트레이터 → 작업 agent 한 단계이고, 예외는 아래 3행뿐이며 `references/contracts.md §prompt 필수 포함 요소` 8번이 이를 강제한다.

| 신호 | 형태 |
|---|---|
| 맥락 전달이 한 번으로 끝남 — 지시 하나에 결과 하나. 편집 dispatch 는 재위임이어도 매번 새 격리 subagent 라 여기 속한다 | 단발 subagent — 병렬 fan-out 도 단발 여러 개다 |
| 맥락을 이어 가며 여러 단계를 주고받음 — 리뷰 · 검토 · 심문 · 설계 검증처럼 findings 를 내고 개선본을 다시 받는 쪽 | agent team — 지목자를 보관하고 라운드 내내 같은 teammate 가 맡는다 |
| team 인데 파일 편집이 필요 | 편집만 격리 subagent 에 한 단계 위임 |

### 표 5 — 격리 여부

| 위임 성격 | 격리 | prompt 에 싣는 것 |
|---|---|---|
| 파일 수정 · 대상이 저장소 안 | worktree 격리, 작업 브랜치 규약 적용 | base epic 이름 · 격리 준수 · base 확인 + 규약 브랜치 생성 |
| 읽기 전용 분석 | 격리 없음 — 현재 브랜치에서 위임 | 산출 경로 계약 |
| 공유 checkout 을 쓰는 teammate 가 편집 | 격리되지 않는다 — 격리 subagent 로 형태 전환 후 재판정 | — |
| 수정 대상이 저장소 밖 | 격리 불가 — 보고하고 fan-out 을 순차로 | — |
| 경량 경로 (계획된 tracked 변경 없음) | 격리 없음 · 토폴로지 가드 · 충돌 사전 분석 · 머지 조정 생략 | 산출 경로 계약 — 파일이 꼭 필요하면 repo 밖 scratchpad 로 한정 |

### 표 6 — 검토 게이트
관점 예시 — reviewer(요구사항↔구현 · 초과 구현 — 선행 정리 task 와 보이스카웃 범위 안 정리는 초과 구현이 아니다 · 회귀 · 설계 원칙) · 단순화(재사용할 수 있는 기존 구현을 두고 새로 짠 중복 · 쓰임이 하나뿐인 추상화와 간접 · 죽은 코드 · 명백한 비효율. finding 은 `기존 구현 또는 제거 대상 ↔ 파일:라인` 을 지목하고, 취향 차이는 finding 이 아니며 버그 탐색은 reviewer 몫) · qa(요구사항 · flow · 엣지케이스↔검증 테스트 · 빈 assert · 기존 하네스 사용) · dba(DB 접촉 시 스키마 변경의 하위 호환 · 락 · 롤백 · 인덱스 · N+1 · 제약조건 정합성) · 규칙 준수(편집한 파일을 Read 로 열어 로드된 규칙 원문(CLAUDE.md·`.claude/rules/*`) ↔ 파일 전체 — 변경 줄만이 아니다. 범위 밖으로 보고된 항목을 뺀 위반은 reject, finding 은 규칙 파일·항목 인용) · 그 밖에 보안 · 성능 · 접근성 · API 호환성 등 작업 성격이 요구하는 관점. 어떤 관점을 세울지는 메인이 분해 시점에 정해 기록한다.

| 산출물 · 경로 | 게이트 | 검증 기준선 |
|---|---|---|
| 무거운 경로 · tracked 편집 | 산출물 성격에 맞는 관점별 게이트를 세운다. 각 관점은 작성 agent 와 다른 agent 가 맡고, 세운 전부가 pass 여야 승급. 레포에 `.claude/rules/` 가 있으면 규칙 준수 관점을, 코드 변경이 있으면 단순화 관점을 포함 | spec 있고 미결 0 → spec / 없음 → 요구사항 · flow · 엣지케이스 |
| 문서 · 설정 (tracked 편집이지만 테스트 대상 아님 — 행 1 보다 우선) | 요구사항↔산출물 관점 1개 이상 (테스트 관점 생략, 사유 기록). 레포에 `.claude/rules/` 가 있으면 규칙 준수 관점을 포함 | 요구사항 |
| 선행 정리 task (보이스카웃 — 행 1·2 보다 우선) | 공개 계약 변화 없음 확인 + 규칙 준수 관점. 실행 코드는 기존 테스트 green, 문서 · 설정(테스트 대상 아님)은 요구사항↔산출물 관점 | 정리 전 동작 · 공개 계약 |
| 경량 · 되돌리기 비용 있는 외부 쓰기 | 쓰기 전 검토 1회 | 요구사항 |
| 경량 · 그 밖 | 비발동 (생략 판정 기록) | — |

### 표 7 — 모드 · 등록 · 경로
진입 시 1회 확정하는 보조 표다.

| 축 | 판정 |
|---|---|
| 우선순위 왼쪽부터 — 단계별 확인 명시 / 종료 조건 판정 가능 / 판정 불가 | HITL / 자율(기본값) / 진입 보류 — 합의 전까지 HITL 규칙 |
| 산출물이 파일(tracked 변경 · 문서 파일 · 외부 시스템 쓰기)이면 / 응답 텍스트뿐이면 | 작업 상태 파일에 등록 / 미등록 |
| 계획된 산출물에 tracked 변경 있음 / 없음 / repo 밖 편집 | 무거운 경로 / 경량 경로 / 격리 불가 · 순차로 낮춤 · 보고 |

## 계약과 절차
| 지금 무엇이 필요한가 | 파일 |
|---|---|
| 도구 확보 · 브랜치 규약 · prompt 필수 요소 · 기록 형식 · plan 기록 · 예산 값 · 보고 형식 | `references/contracts.md` |
| 진입 · 자율 루프 · 직렬 dispatch · 복구 · worktree 정리 · 머지 · 최종 게이트 · 협의체 · 자문 | `references/procedures.md` |

진입 시 여는 것은 `contracts.md` 와 `procedures.md §진입 절차` 다 — 나머지 절차 절은 도달한 순간 읽는다.
