---
description: atelier 를 갱신하는 명령을 안내합니다 (CLI 는 install.sh, 스킬·규칙은 atelier plugins)
argument-hint: ""
allowed-tools: ["Bash"]
---

# atelier update

이 플러그인은 마지막 버전입니다. 지금처럼 계속 동작하지만, CLI 와 규칙을 갱신하지 않습니다. 새 버전은 [atelier CLI](https://github.com/kys0213/atelier) 로 받습니다.

이 커맨드는 설치된 버전만 확인하고 명령을 안내합니다. 명령은 사용자가 터미널에서 실행합니다.

## Step 1 — 버전 확인

```bash
atelier --version
```

## Step 2 — 명령 안내

1. CLI 가 없거나 1.1.0 보다 낮으면 설치합니다. 이후 CLI 를 업데이트하는 명령도 같습니다.
   ```bash
   curl -fsSL https://github.com/kys0213/atelier/releases/latest/download/install.sh | sh
   ```
   macOS arm64 와 Linux x86_64 가 아니면 `/atelier:setup` 의 "소스로 빌드하기"를 안내합니다.
2. 이 플러그인을 CLI 에 든 스킬로 바꿉니다. 바꿀 것을 보여 주고 확인을 받은 뒤 진행합니다.
   ```bash
   ~/.local/bin/atelier plugins install --agent claude-code
   ```
3. 열려 있는 Claude Code 세션을 모두 다시 시작합니다.

옮긴 뒤에는 1번 명령이 CLI 와 스킬·규칙을 함께 갱신합니다.

- **옮기지 않고 규칙만 갱신하기**: CLI 1.1.0 이상에서 아래 명령을 실행합니다. 둘째 명령은 직접 고친 규칙도 덮어쓰고, 바꾸기 전 파일을 `.bak-` 백업으로 남깁니다. 설치하지 않은 규칙이면 2 로 끝나고 새로 놓지 않습니다.
  ```bash
  atelier drift sync --target claude-md
  atelier drift sync --target user-rules
  ```
- **이 플러그인으로 되돌리기**: `~/.local/bin/atelier plugins uninstall --agent claude-code --restore-plugin`
- **git-utils·coding-style 등 흡수된 plugin 의 hook 이 남아 있음**: 옮기기 전에 `/atelier:setup` 을 실행합니다.
- **프로젝트의 코드 스타일 룰**: `/atelier:code-style` 이 점검하고 갱신합니다.

## 에러 처리

- **`atelier` 를 찾지 못함** → 설치되지 않은 것으로 보고 Step 2 의 1번부터 안내합니다. `~/.local/bin/atelier` 가 있으면 `PATH` 에 `~/.local/bin` 을 더하라고 안내합니다.
- **`atelier plugins install` 이 1 로 끝남** → 화면의 할 일을 한 뒤 같은 명령을 다시 실행하게 안내합니다.

## Output Examples

**CLI 1.1.0 이상:**

```
CLI 는 1.1.0 이에요. 이 플러그인은 마지막 버전이라 더 갱신되지 않아요. 옮기려면 터미널에서 실행하세요.
  ~/.local/bin/atelier plugins install --agent claude-code
```

**CLI 가 없거나 1.1.0 보다 낮음:**

```
이 플러그인은 마지막 버전이라 더 갱신되지 않아요. 옮기려면 터미널에서 차례로 실행하세요.
  curl -fsSL https://github.com/kys0213/atelier/releases/latest/download/install.sh | sh
  ~/.local/bin/atelier plugins install --agent claude-code
```
