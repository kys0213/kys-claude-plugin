---
name: git
description: ALWAYS use this skill for ANY git-related task (commit, push, branch, PR, status, diff, log, conflict resolution, unresolved review followup, issue prioritization). Provides automatic quality validation and enforces project conventions. Mechanical calls (guard/hook/reviews) go through the atelier git CLI; commit/branch/PR run as plain git/gh applying the conventions below.
version: 1.0.0
allowed-tools: Bash, AskUserQuestion
---

# Git Workflow Skill

## Description

현재 프로젝트의 **형상관리 워크플로우**를 자동화합니다. 브랜치 생성, TODO별 커밋, push, PR 생성, **rebase conflict 해결**, 미해결 리뷰 정리, 이슈 우선순위 추천을 프로젝트 컨벤션에 맞게 처리합니다.

**이 스킬이 실행되는 경우:**

- "커밋 만들어줘", "변경사항 커밋해줘", "커밋하고 push 해줘"
- "PR 만들어줘", "Pull Request 생성", "커밋하고 PR 까지"
- "브랜치 만들어줘"
- "충돌 해결해줘", "conflict 해결"
- "미해결 리뷰 정리해줘", "리뷰 코멘트 봐줘"
- "뭐부터 작업할까?", "이슈 우선순위 추천해줘"
- 작업 완료 후 자동 커밋/PR 필요 시

---

## GitHub 환경 설정

`gh` CLI 명령 실행 전 환경변수를 로드합니다:

```bash
[ -f ~/.git-workflow-env ] && source ~/.git-workflow-env
```

- GitHub Enterprise 사용 시 필수. 파일이 없으면 사용자가 `export GH_HOST="<호스트>"` 한 줄로 만듭니다 (따옴표 포함)

---

## 도구 경계 (CLI vs plain git/gh)

git 연산마다 **정답 도구가 하나**입니다. 단일 `atelier` 바이너리는 `~/.local/bin/atelier` 에 있습니다. 없으면 https://github.com/kys0213/atelier 의 설치 절을 안내합니다.

| 분류 | 도구 | 연산 |
|---|---|---|
| 조회·plumbing | **plain `git`** | `status`, `diff`, `log`, `push` |
| 컨벤션 쓰기 (정책 적용) | **plain `git` / `gh`** | 커밋·브랜치·PR 생성 |
| 바이너리 필수 (hook·구조화 read) | **`atelier git`** | `reviews`, `guard`, `pr-guard`, `hook` |

| `atelier git` 서브커맨드 | 역할 |
|---|---|
| `atelier git reviews [pr-number]` | 미해결 리뷰 쓰레드 조회 (gh GraphQL → 구조화 JSON) |
| `atelier git guard <write\|commit\|pr>` | 기본 브랜치 보호 / PR 중복 차단 (hook 용) |
| `atelier git hook <register\|unregister\|list>` | settings.json hook 관리 |

> 커밋·브랜치·PR 은 `atelier git` 으로 감싸지 않습니다 — git/gh 가 이미 결정적이라 래핑이 더할 게 없습니다.
> 대신 Jira/Conventional 형식·브랜치 명명·base 분기 같은 **컨벤션을 에이전트가 적용**해 plain git/gh 로 실행합니다.

CLI 인자 형식·출력 계약·git 정책(커밋 형식·브랜치 명명·PR 본문 스타일)은 `references/cli-reference.md` 를 로드합니다.

---

## 커밋·push·PR 워크플로우 (판단 절차)

"커밋해줘 / push 해줘 / PR 만들어줘" 요청 시:

1. **변경사항 확인**: `git status` + `git diff --stat`. 변경이 없으면 안내 후 종료.
2. **안전 검사**: 현재 브랜치가 기본 브랜치(main/master)이면 경고하고 AskUserQuestion 으로 확인 — 거부 시 `git switch -c` 로 새 브랜치 생성을 제안. (PreToolUse guard 가 차단하기도 함.)
3. **커밋 메시지 판단**: 사용자가 메시지를 주면 그대로, 없으면 변경 내용을 분석해 type/scope/description 을 결정. 브랜치명에서 Jira 티켓을 감지해 형식을 선택. 민감 파일(`.env`, `credentials*` 등)은 스테이징에서 제외.
4. **PR pre-check (PR 요청 시)**: diff 스코프를 확정하기 **전에** 브랜치·머지 상태를 검증합니다. 아래 3가지 확인 없이 PR 스코프를 확정하지 않습니다.
   1. **base 와의 관계 확인**: `git fetch origin --prune` 후 `git log --oneline origin/<base>..HEAD` 로 base 에 없는 커밋만 스코프에 담기는지 확인
   2. **이미 머지되었는지 확인**: `gh pr list --state merged --search` + merge-base 비교로 동일 변경이 이미 base(develop/main)에 머지되지 않았는지 확인 — 확인 없이 diff 만 보고 스코핑하면 중복 PR 이 생깁니다
   3. **열린 동일 목적 PR 확인**: `gh pr list --state open` 으로 같은 목적의 PR 이 이미 열려 있는지 확인
   back-merge/hotfix 세션처럼 레포 상태 파악이 흔들렸다면 pre-check 를 처음부터 다시 수행합니다. 상세 명령 예시는 `references/cli-reference.md` §B.3 참조.
   > pre-check 와 별개로, PR 스코프를 확정하는 시점에는 아래 §PR 단위 원칙(요청 1건=PR 1개, base 확정 보고)을 함께 적용합니다.
5. **실행 (plain git/gh)**: `git add -u && git commit -m "<형식 적용한 subject>"` → (push 요청 시) `git push -u origin {브랜치}` → (PR 요청 시) `gh pr create --title ... --body ...`.
6. **결과 안내**: 커밋 subject / PR URL 을 사용자에게 출력.

> 형식·명명·PR 본문 규칙은 `references/cli-reference.md` §B 참조.

---

## 열린 PR 최신화 원칙 (open PR = push까지가 완료)

현재 브랜치에 **열린 PR이 있고** 로컬 HEAD가 upstream보다 앞서 있으면(ahead > 0), 작업 종료 전 **push까지가 완료 조건**이다. 커밋만 하고 종료하면 PR이 최신 커밋을 반영하지 못한 채로 남는다.

**판정 (결정적)**:

```bash
git rev-list --left-right --count @{upstream}...HEAD   # "<behind> <ahead>"
gh pr view --json number,state                          # 현재 브랜치의 열린 PR 존재 여부
```

- `ahead > 0` 이고 PR `state == "OPEN"` 이면 이 원칙이 적용된다.

**Stop hook과의 관계**: `atelier session push-check` (Stop hook)가 이 조건을 감지하면 `[push-check]` 이유와 함께 `{"decision":"block","reason":...}` 로 Stop 을 block 한다. hook 은 **감지만** 하고 push 는 실행하지 않는다 — push 실행은 이 절의 정책에 따라 에이전트가 한다 (CLI = 결정적 감지, Skill = 판단·실행). hook 은 `stop_hook_active` 조건으로 **최대 1회만** block 하므로 두 번째 Stop 시도에서는 막히지 않는다 — hook 은 안전망일 뿐이고, 완료 조건을 지키는 1차 책임은 에이전트의 종료 절차에 있다. CLI 표면은 `references/cli-reference.md` §A.5 참조.

**판단 절차**:

1. ahead 만 있고 behind 가 0이면 → `git push`.
2. behind 도 있으면 rebase 필요 여부를 판단하고, force-push 가 필요하면 아래 §force-push 정책을 따른다.
3. push 가 permission denied 등으로 거부되면 아래 §push 권한 거부 시 사용자 위임 대로 재시도하지 않고 명령을 사용자에게 위임한다 — 이 경우 **위임 보고가 완료 조건을 대체**한다.

**범위 밖** (이 원칙이 적용되지 않는 경우):

- PR 이 없는 브랜치의 로컬 커밋 — 의도적 보류일 수 있다.
- 미커밋 변경 — WIP 여부 판단은 에이전트 몫이다.
- worktree 내부 분해 브랜치 — PR 을 만들지 않으므로 이 원칙의 대상이 아니다 (§PR 단위 원칙 참조).
- upstream 이 설정되지 않은 브랜치(`@{upstream}` 해석 실패) — `push-check` 는 이 경우 silent 이며, 에이전트는 첫 push 를 `git push -u origin <branch>` 로 하여 tracking 을 만든다 (§커밋·push·PR 워크플로우 5번과 동일).

---

## PR 단위 원칙 (요청 1건 = PR 1개)

**기본값: 사용자 요청 1건 = 외부로 나가는 PR 1개.** 내부 분해 단위(Task, worktree 브랜치)는 PR을 생성하지 않는다 — epic/feature 브랜치로 수렴 후 삭제한다.

```
사용자 요청 1건
  └─ epic/feature 브랜치 1개   ← PR은 여기서만, 1개
       ├─ 내부 분해 Task N개        (PR 생성 금지)
       └─ worktree 브랜치 N개       (epic으로 머지 후 삭제, PR 생성 금지)
```

- **핵심은 브랜치 수 제한이 아니라 PR 생성 권한을 요청 단위 1곳으로 모으는 것** — 내부 분해 단위에는 PR 권한을 주지 않는다.
- orchestrator가 요청 1건을 Task 여러 개로 분해하는 것, sub-agent worktree 브랜치가 여러 개 생기는 것은 이 규칙과 충돌하지 않는다 — Task 분해·worktree 브랜치는 이 규칙이 말하는 '단위'가 아니다. worktree 브랜치는 PR 없이 epic 브랜치로 수렴 후 삭제된다 — 그 머지 대상은 `orchestrator` skill 이 정한다.
- PR 분할(스태킹 포함)이 필요하다고 판단되면 **만들기 전에** 분할 근거를 사용자에게 보고하고 결정을 받은 뒤 진행한다 (예: 대형 마이그레이션처럼 리뷰 가능성 때문에 분할이 나은 경우).
- PR 생성 전 base 브랜치를 확정 보고한다 — 위 §커밋·push·PR 워크플로우 4번의 base 관계 확인 절차와 연결된다.

---

## 금지 사항

### 기본 브랜치 직접 수정 금지

기본 브랜치(main/master)에서 직접 `git commit` 또는 `git push` 하지 않습니다 — 항상 위 워크플로우대로 새 브랜치를 만들어 작업합니다.

### force-push 정책

hook 차단 여부와 **별개로 에이전트 스스로 지키는 정책**입니다.

- `git push --force` 는 어떤 경우에도 사용하지 않습니다.
- `--force-with-lease` 는 **이미 push 된 브랜치를 rebase 한 직후** (`references/conflict-resolution.md` 흐름) 한 가지 경우에만 허용합니다.
- 기본 브랜치(main/master)에는 어떤 형태의 force-push 도 하지 않습니다.
- 그 외의 history 재작성이 필요하면 대안을 먼저 제시합니다: `git revert`, 새 커밋으로 수정, 새 브랜치에서 재작업.

### push 권한 거부 시 사용자 위임

- push/force-push 가 permission denied 되면 **같은 명령을 재시도하지 않습니다** — 반복 재시도는 레포 상태 추적만 잃게 합니다.
- 대신 실행할 정확한 명령(브랜치·remote 포함 전체 커맨드)을 정리해 사용자에게 실행을 위임합니다.

### hotfix / back-merge 상태 재확인

- hotfix 는 **target 브랜치(master/main) 기반 워크플로우**를 따릅니다 — develop 기반 워크플로우와 혼동하지 않습니다.
- back-merge 시 `git status`, `git log --graph --oneline` 으로 현재 레포 상태를 먼저 재확인한 뒤 진행합니다.

---

## Default Branch Guard (PreToolUse Hook)

보호 브랜치(기본 브랜치·`develop`·추가 지정 브랜치)에서 저장소 파일을 바꾸는 시도는 **즉시 차단**하고 브랜치 생성을 제안합니다. hook 우회는 브랜치와 무관하게 항상 차단합니다.

| Hook | Matcher | 검사 대상 |
|------|---------|----------|
| Write/Edit Guard | `Write\|Edit` | 파일 생성/수정 (Write 도구) |
| Commit Guard | `Bash` | `git commit`, git 저장소 안 파일을 바꾸는 Bash 명령, hook 우회 |

Commit Guard(`guard commit`)가 보는 Bash 명령:

- **hook 우회 (브랜치 무관 차단, `[Hook Guard]`)**: `--no-verify`(commit/push/merge/am/rebase/pull, 위치·축약·인용 무관), `commit -n`(`-an` 같은 묶음 포함), `core.hooksPath` 변경(`git -c`·`--config-env`·`git config`, env 의 `GIT_CONFIG_PARAMETERS`(core.hooksPath 포함)·`GIT_CONFIG_KEY_<n>=core.hooksPath`), `HUSKY=0`, `SKIP=`(env 접두·export·영구 대입), `.git/hooks` 아래 파일의 삭제·이동·덮어쓰기·`chmod`(Write 도구 포함, `.git/hoo*` 처럼 `hooks` 와 맞을 수 있는 glob·변수 경로 포함). env 우회(`HUSKY=0`·`SKIP=`·`GIT_CONFIG_*`)는 git 서브커맨드가 commit/push/merge/am/rebase/pull/cherry-pick/revert 일 때만 판정합니다. 따옴표가 닫히지 않은 명령도 읽을 수 있는 데까지 판정합니다. hook 이 실패하면 우회하지 말고 원인을 고칩니다.
- **보호 브랜치에서 파일 수정 (차단)**: 리다이렉트, `sed`/`perl`/`awk` in-place, `rm`·`mv`·`cp`·`touch`·`mkdir`·`tee`·`truncate`·`install`·`ln`·`dd`·`chmod`, `find -delete`/`-exec`, `patch`, `tar -x`, `unzip`, `curl -o`, `wget -O`, `rsync`, `git apply/am/rm/mv`·`stash pop|apply`. `env`·`sudo`·`nohup`·`timeout`·`time`·`command`·`exec`·`builtin`·`xargs`·`bash -c`·명령 치환(따옴표 없는 heredoc 본문 안 포함)을 통해서도 판정합니다. 어떤 저장소에도 속하지 않는 경로는 통과하되, 저장소를 품은 상위 폴더를 재귀로 지우거나 푸는 명령(`rm -rf ..`, `find .. -delete`, `tar -x -C ..`)은 그 저장소 기준으로 판정합니다.
- **내부를 확인할 수 없는 실행 (`--opaque-exec`, 기본 차단)**: 스크립트·인라인 코드를 실행하는 `node`/`python`/`ruby`/`perl`/`deno`/`bun`/`sh`, `./x`, `source`, `eval`, 파싱 불가 명령, 해석 안 되는 `$VAR` 대상. 같은 명령에서 앞서 리터럴 절대경로로 대입한 변수(`L=/tmp/x; mkdir -p $L`)는 명령 줄 전체가 단순한 형태(맨 앞의 대입 + 일반 명령)일 때만 펼쳐서 판정합니다. 조건부 대입·치환·반복문·`cd` 등이 섞이면 펼치지 않습니다 (허용 형태는 `references/cli-reference.md` §2).

1. PreToolUse hook → `atelier git guard write` 또는 `atelier git guard commit` 실행
2. hook 우회면 브랜치와 무관하게 exit 2 로 차단. 보호 브랜치에서 수정이 확정되면 exit 2 로 차단 → Claude가 `git switch -c`로 새 브랜치 생성 → 재시도 시 pass
3. 내부를 확인할 수 없는 실행도 기본으로 exit 2 로 차단합니다. 저장소 파일을 바꾸지 않는 조회면 인터프리터·스크립트 없이(`ls`·`cat`·`grep` 등) 다시 시도하고, 바꾼다면 `git switch -c`로 새 브랜치를 만든 뒤 재시도합니다. `--opaque-exec ask` 면 exit 0 + stdout JSON(`permissionDecision: "ask"`)으로 사용자 확인을 요청합니다.
4. 각 대상은 **그 대상이 속한 저장소의 브랜치**로 판정합니다 (다른 저장소·worktree 는 그 저장소의 브랜치 기준). Write 도구도 같은 규칙입니다. 같은 명령 줄에서 `git switch -c <b>`·`git switch <b>`·`git checkout -b <b>` 뒤에 `&&` 로 이어진 명령은 `<b>` 기준으로 판정하고, `;`·`||`·줄바꿈 뒤나 이름을 알 수 없는 브랜치(`git checkout main`·`git switch -`)로 다시 전환한 뒤는 원래 브랜치 기준입니다.
5. 네트워크 호출 없이 로컬 캐시만 사용. rebase/merge/detached HEAD 상태와 기본 브랜치 감지 실패 시에는 차단하지 않음 (안전)

차단 메시지는 현재 브랜치·대상 저장소·프로젝트(명령 cwd)·발동 규칙·브랜치 확인 안내·해소 명령 순서로 나옵니다. **가드 오작동을 의심하기 전에 메시지의 브랜치부터 확인합니다.** 알려진 한계(정책상 통과): 인터프리터가 아닌 도구(`cargo`·`npm`·`pnpm`·`yarn`·`npx`·`make` 등)는 아예 검사하지 않고, 인터프리터는 `python -m pytest|unittest`·`node --test`·`bun test`/`deno test` 호출만 신뢰합니다. 스크립트 내부, 절대경로 스크립트, alias·셸 함수도 검사하지 않습니다. 별도 Bash 호출로 쪼갠 우회(예: 한 호출에서 `export HUSKY=0`, 다음 호출에서 `git commit`)는 잡지 못하고, `git checkout/restore/reset/merge/pull` 의 작업 트리 변경은 쓰기로 보지 않습니다. `setup guard` 가 등록하는 hook 은 `--opaque-exec` 를 넘기지 않으므로(기본 block 적용), 바꾸려면 hook command 에 플래그를 직접 추가합니다.

hook 은 `atelier git setup guard` 로 등록·재설정하고 `atelier git hook unregister` 로 끕니다 (`references/cli-reference.md` §3·§4). 끄기 전에 AskUserQuestion 으로 확인합니다.

---

## references 로드 가이드

판단·프로토콜이 필요한 git 워크플로우는 아래 references 를 progressive disclosure 로 로드합니다.

| reference | 언제 로드 | 관련 흐름 |
|---|---|---|
| `references/cli-reference.md` | CLI 인자 형식·출력 계약, 또는 커밋 형식·브랜치 명명·PR 본문 정책이 필요할 때 | 커밋/브랜치/PR 실행 |
| `references/conflict-resolution.md` | rebase 충돌의 ours/theirs 반전 gotcha·파일별 분할정복 정책 (mechanical git 은 모델이 직접) | "충돌 해결해줘" / rebase 중 |

> hook·guard·구조화 read(reviews) 만 `atelier git` CLI 로 위임하고, 커밋·브랜치·PR 은 정책을 적용해 plain git/gh 로 실행합니다. references 는 **판단·정책**이 필요한 부분을 담습니다.
> 여러 변경의 머지 조정(순서·worktree 통합)이 필요하면 `orchestrator` skill 로 위임합니다.

---

## 핵심 원칙

1. **작은 단위 커밋**: TODO별로 명확한 진행상황 추적
2. **외부 병합은 PR Only**: 외부로 나가는 병합(요청 단위 결과를 base 브랜치에 반영)은 반드시 Pull Request를 통해서만. 내부 분해 단위(worktree 브랜치)는 PR 없이 epic 브랜치로 로컬 수렴 후 삭제한다 (§PR 단위 원칙 참조).
3. **도구 경계 준수**: hook·guard·reviews 는 `atelier git` CLI, 커밋·브랜치·PR 은 컨벤션을 적용한 plain git/gh
4. **Rebase 우선**: merge 대신 rebase로 깔끔한 히스토리 유지
