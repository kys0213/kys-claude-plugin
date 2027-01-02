---
description: atelier CLI 로 옮기는 명령을 안내하고, 흡수된 옛 plugin 의 hook 을 정리합니다 (guard 등록·해제 포함)
argument-hint: ""
allowed-tools: ["Bash", "AskUserQuestion"]
---

# atelier setup

이 플러그인은 마지막 버전입니다. 지금처럼 계속 동작하지만, CLI 를 설치하거나 `~/.claude` 에 규칙을 놓는 일은 하지 않습니다. 그 일은 [atelier CLI](https://github.com/kys0213/atelier) 의 `atelier plugins` 가 합니다.

이 커맨드는 옛 hook 을 정리하고(Step 2) 옮기는 명령을 안내합니다(Step 3). settings.json 은 직접 편집하지 않고 `atelier git hook`·`atelier git setup guard` 로만 바꿉니다.

guard 를 등록하거나 끄는 요청이면 §Guard 관리 만 수행합니다.

## Step 1 — CLI 확인

```bash
atelier --version
```

- 1.1.0 이상 → Step 2 로 진행합니다.
- `atelier` 를 찾지 못하는데 `~/.local/bin/atelier` 가 있음 → 다시 설치하지 않고 `PATH` 에 `~/.local/bin` 을 더하라고 안내합니다.
- 없거나 1.1.0 보다 낮음 → 사용자가 터미널에서 실행할 명령을 안내합니다. 대신 실행하지 않습니다. 설치한 뒤 `/atelier:setup` 을 다시 실행하라고 알리고 끝냅니다.
  ```bash
  curl -fsSL https://github.com/kys0213/atelier/releases/latest/download/install.sh | sh
  ```

### 소스로 빌드하기

`install.sh` 는 macOS arm64 와 Linux x86_64 만 지원합니다. 다른 환경(Intel Mac, Linux arm64 등)에서는 Rust(rustup)와 git 을 설치한 뒤 소스로 빌드하도록 안내합니다. 이 환경에서의 동작은 보장하지 않습니다.

```bash
git clone --depth 1 --branch v1.1.0 https://github.com/kys0213/atelier atelier-src && cargo build --release --locked --manifest-path atelier-src/Cargo.toml && mkdir -p ~/.local/bin && install -m 755 atelier-src/target/release/atelier ~/.local/bin/atelier
```

## Step 2 — 흡수된 plugin 의 hook 마이그레이션

atelier 가 흡수한 6개 plugin(git-utils, coding-style 등)을 쓰던 환경에는 `~/.claude/settings.json` 에 **frozen plugin 경로**의 hook 이 남아 있을 수 있습니다. `atelier plugins install` 은 이 hook 을 옮기지 않으므로 먼저 정리합니다.

```
1. atelier git hook list --project-dir "$HOME" 으로 현재 등록 현황 조회 (없으면 Step 3 으로)
2. 출력의 모든 command 문자열 순회, 다음 정규식에 매칭되는 entry 수집 (없으면 Step 3 으로):
     .*/plugins/(github-autopilot|coding-style)/hooks/(<file>)\.sh
     .*/plugins/git-utils/scripts/(default-branch-guard.*)\.sh
     .*/plugins/atelier/scripts/(default-branch-guard.*)\.sh
     .*/atelier/[^/]*/hooks/(check-cli-version|guard-pr-base|protect-stagnation|suggest-simplify)\.sh
3. 사용자에게 제거·치환 목록을 보여주고 AskUserQuestion 으로 확인. 질문할 수 없으면 바꾸지 않고 목록만 보고
4. 변경 전 ~/.claude/settings.json 을 settings.json.bak-<timestamp> 로 백업 (cp)
5. 매칭 entry 마다: atelier git hook unregister <type> '<old-command>' --project-dir "$HOME"
6. 아래 표에서 "guard 재등록" 에 해당하는 entry 가 하나라도 있었으면 한 번만 실행:
     atelier git setup guard --project-dir "${CLAUDE_PROJECT_DIR:-.}" --scope user
```

| frozen 경로 | 처리 |
|---|---|
| `github-autopilot/hooks/check-cli-version.sh` | 제거만 |
| `github-autopilot/hooks/guard-pr-base.sh` | 제거만 |
| `github-autopilot/hooks/protect-stagnation.sh` | 제거만 |
| `coding-style/hooks/suggest-simplify.sh` | 제거만 |
| `atelier/<버전>/hooks/` 아래의 위 네 스크립트 | 제거만 |
| `git-utils/scripts/default-branch-guard-hook.sh` (또는 atelier 의 동명 스크립트) | 제거 후 guard 재등록 |
| `git-utils/scripts/default-branch-guard-commit-hook.sh` (또는 atelier 의 동명 스크립트) | 제거 후 guard 재등록 |

- unregister 의 command 인자는 **list 에서 발견된 문자열 그대로** 사용합니다. JSON 의 이스케이프를 푼 값을 작은따옴표로 감싸고, 안의 `'` 는 `'\''` 로 바꿉니다. 큰따옴표로 감싸면 셸이 `$HOME` 같은 값을 펼쳐서 항목을 찾지 못합니다.
- `--project-dir` 에는 **보호 대상 프로젝트 repo** 를 넘깁니다.
- **멱등성**: 정리가 끝난 settings.json 에 재실행하면 변경 0건이어야 합니다.

## Step 3 — 옮기는 명령 안내

사용자가 터미널에서 실행할 명령을 안내합니다. 바꿀 것을 보여 주고 확인을 받는 명령이라 대신 실행하지 않습니다.

1. 바꿀 것을 먼저 봅니다. 아무것도 바꾸지 않습니다.
   ```bash
   ~/.local/bin/atelier plugins install --agent claude-code --dry-run
   ```
2. 옮깁니다. 이 플러그인을 CLI 에 든 스킬로 바꿉니다. 말투·push-check·모델 확인을 켜고, agent team 은 지금 고른 값을 따르고, 규칙과 guard 는 쓰고 있을 때만 이어받습니다.
   ```bash
   ~/.local/bin/atelier plugins install --agent claude-code
   ```
3. 열려 있는 Claude Code 세션을 모두 다시 시작합니다.

이 플러그인으로 되돌리려면 아래 명령을 실행합니다.

```bash
~/.local/bin/atelier plugins uninstall --agent claude-code --restore-plugin
```

## Guard 관리

**한 프로젝트에만 등록:**

```bash
atelier git setup guard --project-dir "${CLAUDE_PROJECT_DIR:-.}" --scope project
```

**개인 설정에 등록하거나 다시 등록:** 위 명령의 `--scope` 를 `user` 로 바꿉니다. 옛 등록의 정리까지 함께 합니다.

**끄기:**

1. 프로젝트와 사용자 범위를 모두 조회합니다.
   ```bash
   atelier git hook list PreToolUse --project-dir "${CLAUDE_PROJECT_DIR:-.}"
   atelier git hook list PreToolUse --project-dir "$HOME"
   ```
2. command 에 `atelier` 와 `git guard write`·`git guard commit`·`git guard pr`(또는 `git pr-guard`)이 든 항목을 보여주고, 무엇을 끌지 AskUserQuestion 으로 확인합니다. 없으면 등록된 guard 가 없다고 알리고 끝냅니다.
3. 고른 항목마다 조회에 쓴 `--project-dir` 로 실행합니다. command 는 Step 2 와 같이 인용합니다.
   ```bash
   atelier git hook unregister PreToolUse '<조회한 command>' --project-dir "<조회한 범위>"
   ```

## 에러 처리

- **`atelier git hook`·`atelier git setup guard` 가 exit 1** (`Error: ...`, 예: settings.json 이 깨진 JSON) → stderr 원문을 보여 주고 멈춥니다. 파일을 대신 고치지 않습니다. Step 2 의 5 뒤에 6 이 실패했으면 guard 가 꺼져 있다고 알리고, 원인을 고친 뒤 6 을 다시 실행하게 합니다.
- **기본 브랜치를 감지하지 못함** → `"defaultBranch": null` 로 보고됩니다. `--scope user` 에서는 정상 출력이고, `--scope project` 에서는 `main`·`master`·`develop` 이 아닌 기본 브랜치의 보호가 제한될 수 있다고 안내합니다.
- **`atelier plugins install` 이 1 로 끝남** → 화면의 할 일을 한 뒤 같은 명령을 다시 실행하게 안내합니다.

## Output Examples

**CLI 가 없거나 1.1.0 보다 낮음:**

```
이 플러그인은 마지막 버전이에요. 지금처럼 계속 동작해요.
옮기려면 먼저 터미널에서 CLI 를 설치하세요. 그다음 /atelier:setup 을 다시 실행하세요.
  curl -fsSL https://github.com/kys0213/atelier/releases/latest/download/install.sh | sh
```

**정리할 hook 없음:**

```
정리할 옛 hook 이 없어요. 터미널에서 실행하세요. 먼저 --dry-run 을 붙이면 바꿀 것만 볼 수 있어요.
  ~/.local/bin/atelier plugins install --agent claude-code
끝나면 열려 있는 Claude Code 세션을 모두 다시 시작하세요.
```

**옛 hook 을 정리함:**

```
옛 hook 2개를 지우고 guard 를 다시 등록했어요 (백업: ~/.claude/settings.json.bak-20270105-093012).
이제 터미널에서 실행하세요.
  ~/.local/bin/atelier plugins install --agent claude-code
```
