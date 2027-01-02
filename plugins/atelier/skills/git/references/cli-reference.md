# atelier git — CLI 표면 + git 정책 레퍼런스

`atelier git` CLI 는 **기계적 호출이 꼭 필요한 연산**(hook·guard·구조화 read)만 담당한다.
커밋·브랜치·PR 생성은 결정적 래핑이 더할 게 없으므로 **에이전트가 plain `git`/`gh` 를 직접 호출**하되,
아래 정책(컨벤션)을 적용한다.

```bash
atelier git --version    # 버전 확인
atelier git --help       # 전체 도움말 (reviews / guard / hook / setup / pr-guard)
```

## 도구 경계 (이 연산엔 이 도구 하나)

| 분류 | 도구 | 예시 |
|---|---|---|
| 조회·plumbing (정책 없음, determinism 더할 것 없음) | **plain `git`** | `status`, `diff`, `log`, `push` |
| 컨벤션을 담은 쓰기 (정책 적용) | **plain `git` / `gh`** | 커밋(Jira·Conventional), 브랜치(명명·base), PR(`gh pr create`) |
| 바이너리 필수 (hook·구조화 read·hook 설치) | **`atelier git`** | `guard`, `pr-guard`, `hook`, `setup`, `reviews` |

리트머스: *"gh 출력을 구조화하거나, PreToolUse hook 이거나, settings.json 편집인가?"*
→ Yes 면 `atelier git`, No(순수 조회·컨벤션 쓰기)면 plain `git`/`gh`.

---

# A. `atelier git` CLI (기계적 호출)

## 1. 미해결 리뷰 조회

```bash
atelier git reviews [pr-number]
```

**출력 (JSON):** PR 제목, URL, 리뷰 쓰레드 목록.

> PR 번호 미지정 시 현재 브랜치의 PR 을 자동 감지한다. gh GraphQL 응답을 구조화 JSON 으로
> 변환하는 결정적 read 라 CLI 가 담당한다. 결과 해석·후속 액션(리뷰 정리) 제안은 git skill 이 판단한다.

## 2. Tool Guard (branch 보호 · PR 중복)

```bash
atelier git guard <write|commit|pr> --project-dir=<p> [--create-branch-script=<s>] [--default-branch=<b>] [--protected-branches=<csv>] [--opaque-exec <block|ask|allow>]
```

- `write`/`commit`: 보호 브랜치에서 차단 시 exit 2 + stderr, 통과 시 exit 0, 확인 요청(Ask) 시 exit 0 + stdout JSON (아래). 차단 메시지의 브랜치 생성 안내는
  `--create-branch-script` 값(기본 `git switch -c`)을 출력한다.
- `commit` (Bash matcher) 판정:
  - **hook 우회 — 브랜치 무관 차단**: `--no-verify`(commit/push/merge/am/rebase/pull, 위치·축약·인용 무관), `commit -n`/`-an`류, `core.hooksPath`(`git -c`·`--config-env`·`git config`, env 의 `GIT_CONFIG_PARAMETERS`(core.hooksPath 포함)·`GIT_CONFIG_KEY_<n>=core.hooksPath`), `HUSKY=0`, `SKIP=`(env 접두·export·영구 대입), `.git/hooks` 아래 파일 변경(삭제·이동·덮어쓰기·`chmod`, `write` 대상 포함, `.git` 바로 아래가 `hooks` 와 맞을 수 있는 glob·변수인 미해석 경로 포함). env 우회(`HUSKY=0`·`SKIP=`·`GIT_CONFIG_*`)는 git 서브커맨드가 commit/push/merge/am/rebase/pull/cherry-pick/revert 일 때만 판정한다. 닫히지 않은 따옴표·치환이 있으면 입력 끝에서 닫힌 것으로 읽어 판정하고, 내부 불명 실행 hit 를 하나 더한다. 메시지는 `[Hook Guard] ...(브랜치 무관)`, exit 2.
  - **보호 브랜치 파일 수정 — 차단**: 리다이렉트, in-place `sed`/`perl`/`awk`, `rm`/`mv`/`cp`/`touch`/`mkdir`/`tee`/`truncate`/`install`/`ln`/`dd`/`chmod`, `find -delete`/`-exec`, `patch`, `tar -x`, `unzip`, `curl -o`, `wget -O`, `rsync`, `git apply/am/rm/mv`·`stash pop|apply` (`env`/`sudo`/`nohup`/`timeout`/`time`/`command`/`exec`/`builtin`/`xargs`/`bash -c`·명령 치환 경유 포함, 따옴표 없는 heredoc 본문의 치환 포함). 대상은 그 대상이 속한 저장소의 브랜치로 판정하고(다른 저장소/worktree 는 그 저장소 브랜치, 프로젝트 `--default-branch` pin 은 같은 저장소의 linked worktree 에도 적용), 어떤 저장소에도 속하지 않으면 통과한다. 단 저장소를 품은 상위 폴더를 재귀로 지우거나 푸는 명령(`rm -rf ..`, `find .. -delete`)은 그 저장소 기준으로 판정한다. `write` 도 같은 규칙이다. 같은 줄에서 `git switch -c <b>`·`git switch <b>`·`git checkout -b|-B <b>` 뒤에 `&&` 로 이어진 효과는 그 저장소의 `<b>` 기준으로 판정하고, `;`·`||`·줄바꿈 이후나 이름을 정할 수 없는 전환(`git checkout <b>`·`git switch -`·동적 인자·`--detach`) 이후는 원래 브랜치 기준이다. 실행 여부가 불확실한 `cd`(`||` 로 이어지거나 and-or 목록 중간에 있는 `cd`) 이후의 cwd 는 미해석 대상으로 보고(`cd x || exit`·`cd x || { …; exit; }` 은 예외, 단 그룹 안의 `exit` 가 조건부면 예외 아님), 함수 본문 안의 `cd` 는 호출자의 cwd 를 바꾸지 않는다.
  - **내부를 확인할 수 없는 실행** (`node`/`python`/`ruby`/`perl`/`deno`/`bun`/`sh` + 스크립트·인라인 코드, `./x`, `source`, `eval`, 파싱 불가 명령, 해석 안 되는 `$VAR` 대상): `--opaque-exec` 정책을 따른다.
  - **같은 명령 안에서 대입한 변수**: 명령 줄 전체가 아래의 단순한 형태일 때만 `$L`·`${L}` 을 값으로 바꾸고, 경로를 직접 쓴 명령과 똑같이 판정한다. 하나라도 벗어나면 어떤 변수도 바꾸지 않고 미해석 대상으로 둔다.
    - 맨 앞에 대입만 온다: `L=/tmp/x` 처럼 리터럴 절대경로를 한 문장에 하나씩 대입하고 `;`·줄바꿈·`&&` 로 끝낸다. 같은 이름은 한 번만 대입한다. 값에는 영문·숫자·`/._-+@` 만 쓰고 `..` 는 쓰지 않는다.
    - 이름은 영문 한 글자, 또는 `DIR`·`LOG`·`LOG_DIR`·`OUT`·`OUT_DIR`·`TMP`·`WORK`·`WORK_DIR` 이다. 다른 이름은 셸이 특별하게 다룰 수 있다.
    - 뒤에는 변수를 바꾸지 않는 명령만 온다: 파일·텍스트 명령(`cat`·`mkdir`·`tee`·`grep` 등), `git`·`gh`, 빌드 도구(`cargo`·`npm`·`make` 등), `echo`. `;`·줄바꿈·`&&`·`||`·`|` 로 잇는다. `cd`·`printf`·`export`·`find`·`xargs`·인터프리터·경로로 쓴 명령, 예약어·괄호·`&` 가 있으면 벗어난다.
    - 리다이렉트는 `>`·`>>`·`<`·`2>&1` 과 구분자를 따옴표로 감싼 heredoc(`<<'EOF'`)만 쓴다.
    - 바꿀 수 있는 변수 말고 다른 확장이 없다: `$(…)`·`$HOME`·`${L%…}`·백틱·glob·`~`·역슬래시·주석(`#`)이 있으면 벗어난다. 작은따옴표와 heredoc 본문 안의 글자는 상관없다. `$L` 바로 뒤에는 `/`·`"`·단어 끝만 올 수 있어 `$L보고서` 는 `${L}보고서` 로 쓴다.
- `--opaque-exec <block|ask|allow>` (기본 `block`): 위 내부 불명 실행에 대한 **보호 브랜치** 정책. `block` = exit 2(메시지가 조회면 인터프리터·스크립트 없이 재시도, 수정이면 새 브랜치를 안내), `allow` = exit 0, `ask` = exit 0 + stdout 에
  `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","permissionDecisionReason":"...","additionalContext":"..."}}` 한 줄을 출력해 사용자 확인을 요청한다. 보호 브랜치가 아니면 영향 없다.
- 차단 메시지 구성: 현재 브랜치, 대상 저장소, 프로젝트(+ 명령 cwd), 발동 규칙(기본 브랜치 pin/자동 감지·develop·`--protected-branches`), "가드를 의심하기 전에 브랜치부터 확인" 안내, 해소 명령. payload 최상위 `cwd` 를 명령 cwd 로 읽는다.
- **알려진 한계 (정책상 통과)**: 인터프리터가 아닌 도구(`cargo`·`npm`·`pnpm`·`yarn`·`npx`·`make` 등)는 아예 검사하지 않는다. 인터프리터는 신뢰 호출(`python -m pytest|unittest`, `node --test`, `bun test`/`deno test`)만 통과한다. 그 밖에 절대경로 스크립트(`/x/run.sh`), alias·셸 함수·스크립트 내부, `curl -O`·옵션 없는 `wget` 도 통과한다. 별도 Bash 호출로 쪼갠 우회(예: 한 호출에서 `export HUSKY=0`, 다음 호출에서 `git commit`)는 잡지 못하고, `git checkout/restore/reset/merge/pull` 의 작업 트리 변경은 쓰기로 보지 않는다. `$TMPDIR` 같은 미해석 대상은 보호 브랜치에서 `--opaque-exec` 정책(기본 차단)을 따른다. 다른 저장소의 기본 브랜치 감지가 실패하면 fail-open.
- `pr`: 현재 브랜치에 열린 PR 이 있으면 `gh pr create` 차단 (exit 2). branch 옵션 불필요. legacy alias: `atelier git pr-guard`.
- `--default-branch` 미지정 시 guard 가 런타임에 readonly 감지(`origin/HEAD` → main/develop/master 추측)한다.
  이 값을 박는 것은 `atelier git setup guard` 의 책임이다 (§4).

> **이 명령은 hook 런타임이다.** stdin 으로 PreToolUse 페이로드를 받고 exit 2 로 차단, exit 0 + stdout JSON 으로 확인 요청(Ask)을 신호한다.
> 등록·설치용으로 호출하지 않는다 — 그건 §4 다.

## 3. Hook 관리

```bash
atelier git hook register <hookType> <matcher> <command> [--timeout=<n>] [--project-dir=<p>]
atelier git hook unregister <hookType> <command> [--project-dir=<p>]
atelier git hook list [hookType] [--project-dir=<p>]
```

> settings.json 편집은 결정적 변환이라 CLI 가 담당한다 (LLM 이 직접 Write 하지 않음).
> `register` 는 command **완전 일치**로만 기존 항목을 지운다 — 옛 형식(예: 꼬리에 `--default-branch main`)을
> 정리하려면 §4 를 쓴다. 개별 hook(PR Guard 등) 등록에만 직접 사용한다.

## 4. Guard hook 설치 (`setup guard`)

```bash
atelier git setup guard --project-dir <PATH> --scope <user|project> [--dry-run]
```

Write/Edit·Commit guard 2종의 감지·마이그레이션·등록을 한 번에 수행하는 **설치** 명령이다. §2 의 guard
(런타임)와 별개 surface 인 이유: 런타임은 exit 2 가 "차단" 이라 설치 실패를 그 코드로 신호할 수 없다.
이 명령은 성공 시 JSON + exit 0, 실패 시 `Error: ...` + exit 1 이며 **절대 exit 2 를 내지 않는다.**

수행 순서:

1. `git remote set-head origin --auto` (project-dir 기준) — `origin/HEAD` warm-up. 실패해도 계속 진행하고
   `originHeadWarmed: false` 로 보고한다.
2. 기본 브랜치 감지 — `gh repo view --json defaultBranchRef` → 실패 시 readonly 감지. 값이 없거나 공백이면
   **`--default-branch` 플래그를 통째로 생략**한다 (값 없는 플래그는 hook 실행 시 clap 파싱 실패 → exit 2 →
   모든 편집 차단).
3. `atelier git guard write `/`atelier git guard commit ` **접두** 일치 기존 엔트리 제거 (마이그레이션).
4. `PreToolUse`/`Write|Edit` + `PreToolUse`/`Bash` 를 **단일 쓰기**로 등록.

- `--scope user` 는 `--default-branch` 를 박지 않는다 — 전역 pin 하나가 모든 프로젝트에 한 repo 의 기본
  브랜치를 강요하기 때문(#810). 1단계 warm-up 이 런타임 감지로 대체한다. pin 이 필요하면 `--scope project`.
- `--project-dir` 는 **보호 대상 repo** 다 (warm-up·감지의 앵커). settings.json 경로는 scope 가 정한다:
  `user` → `$HOME/.claude/settings.json`, `project` → `<project-dir>/.claude/settings.json`.
- settings.json 에는 `--project-dir "${CLAUDE_PROJECT_DIR:-.}"` 가 **리터럴로** 기록된다 (hook 실행 시점 expand).
- `--dry-run` 은 계획(등록될 command, 제거될 항목)만 출력하고 파일을 쓰지 않는다.
- 재실행은 멱등이다.
- 등록되는 hook 은 `--opaque-exec` 를 넘기지 않으므로 기본 block 이 적용된다. 바꾸려면 hook command 에 플래그를 직접 추가한다.

**출력 (JSON):**

```json
{
  "scope": "project",
  "settingsPath": "/work/my-repo/.claude/settings.json",
  "defaultBranch": "trunk",
  "originHeadWarmed": true,
  "commands": [
    "atelier git guard write --project-dir \"${CLAUDE_PROJECT_DIR:-.}\" --default-branch trunk",
    "atelier git guard commit --project-dir \"${CLAUDE_PROJECT_DIR:-.}\" --default-branch trunk"
  ],
  "removed": [],
  "dryRun": false
}
```

> `removed` 는 접두 매칭으로 정리된 옛 등록분이다 — 비어 있지 않으면 마이그레이션이 일어난 것이다.
> guard hook 을 끌 때는 `hook list` 로 찾은 command 문자열을 그대로 `hook unregister` 에 넘긴다 (§3). 재설정은 이 명령을 다시 실행한다.

## 5. push-check (Stop hook)

```bash
atelier session push-check --project-dir <dir>   # stdin: Stop hook payload
```

- **항상 exit 0** — guard(§2)처럼 exit 코드로 차단을 신호하지 않고, block 은 stdout 의 `{"decision":"block","reason":"[push-check] ..."}` 로 신호한다.
- 판정 조건과 push 정책은 `git` skill `SKILL.md` §열린 PR 최신화 원칙 이 단일 출처다.

---

# B. git 정책 (에이전트가 plain git/gh 로 적용)

결정적 래핑이 git/gh 가 이미 주는 것 이상을 더하지 않으므로 CLI 로 감싸지 않는다.
에이전트가 아래 컨벤션을 적용해 직접 실행한다.

## 1. 브랜치 생성

```bash
git fetch origin --prune
git switch -c <branch-name> origin/<base>   # base 최신 기준으로 분기
```

- base 미지정 시 기본 브랜치(`gh repo view --json defaultBranchRef -q .defaultBranchRef.name`,
  실패 시 main/develop/master)에서 분기한다.
- 작업 전 uncommitted 변경이 있으면 먼저 커밋/stash 하도록 안내한다.

### 브랜치 명명 규칙

**Jira 티켓 브랜치** — 패턴 `WAD-0212`, `feat/WAD-0212`, `feat/wad-0212`(커밋 시 자동 대문자) → 커밋 형식 `[TICKET] type: description`.

**일반 브랜치**

| 타입     | 패턴         | 예시                | 커밋 형식                      |
| -------- | ------------ | ------------------- | ------------------------------ |
| 기능     | `feature/*`  | `feature/user-auth` | `feat(scope): description`     |
| 수정     | `fix/*`      | `fix/memory-leak`   | `fix(scope): description`      |
| 문서     | `docs/*`     | `docs/api-guide`    | `docs(scope): description`     |
| 리팩터링 | `refactor/*` | `refactor/cleanup`  | `refactor(scope): description` |
| 성능     | `perf/*`     | `perf/optimize`     | `perf(scope): description`     |
| 테스트   | `test/*`     | `test/unit`         | `test(scope): description`     |

## 2. 커밋 생성

```bash
git add -u                     # tracked 변경만 (민감파일 제외 확인 후 필요시 개별 add)
git commit -m "<subject>" [-m "<body>"]
```

**Subject 형식 (Conventional / Jira):**

- Jira 브랜치(`feat/wad-0212`) → `[WAD-0212] feat: implement user authentication`
- scope 지정 → `feat(auth): implement user authentication`
- type 은 `feat`·`fix`·`docs`·`style`·`refactor`·`test`·`chore`·`perf` 중 하나.

**적용 순서:** 브랜치명에서 Jira 티켓 감지 → 형식 선택 → 민감 파일(`.env`, `credentials*` 등) 스테이징 제외 → 커밋.

## 3. PR 생성

### PR pre-check (스코프 확정 전 필수)

diff 스코프를 확정하기 전에 브랜치·머지 상태를 검증한다. 3가지 확인 없이 스코프를 확정하지 않는다.

```bash
# 1. base 와의 관계 확인 — base 에 없는 커밋만 스코프에 담기는지
git fetch origin --prune
git log --oneline origin/<base>..HEAD

# 2. 동일 변경이 이미 base 에 머지되었는지 확인
gh pr list --state merged --search "<핵심 키워드>" --limit 10
git merge-base --is-ancestor HEAD origin/<base> && echo "HEAD 가 이미 base 에 포함됨 — PR 불필요"

# 3. 열린 동일 목적 PR 존재 여부 확인
gh pr list --state open --search "<핵심 키워드>"
gh pr list --head <branch>   # 현재 브랜치의 기존 PR
```

- 1번 출력이 비어 있으면 base 에 더할 커밋이 없다 — PR 을 만들지 않고 사용자에게 상태를 보고한다.
- back-merge/hotfix 세션에서 레포 상태 파악이 흔들렸다면 pre-check 를 처음부터 다시 수행한다.

### 실행

```bash
git push -u origin <branch>
gh pr create --base <default-branch> --title "<title>" --body "<body>"
```

- base 는 `gh` 가 자동 감지하므로 명시 안 해도 되지만, 비표준 기본 브랜치면 `--base` 로 지정한다.
- Jira 브랜치면 제목을 `[TICKET] <title>` 로 prefix 한다.
- **PR 본문 스타일:** 토스 PR 템플릿 4단 고정(왜 / 무엇을 / 어떻게 / 확인 방법) + 친근한 해요체 단문 + 목록과 문단 구분(별개 항목은 목록, 이어지는 생각은 짧은 문단).
  풀 용어가 있으면 4단 뒤, 본문 맨 끝에 `## 용어 사전` 을 붙인다 (없으면 만들지 않는다).
  **섹션 4단 고정은 이 절이 단일 출처**이고, 그 안을 채우는 작문 기준(표준 용어와 용어 사전·맥락 이전)은 `communicate` 스킬이 단일 출처다 — PR 은 그 기준의 채널 특수화다.
