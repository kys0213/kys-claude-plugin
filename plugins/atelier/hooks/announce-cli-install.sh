#!/usr/bin/env bash
# SessionStart 의 일반 stdout 은 Claude 의 맥락으로만 들어갑니다. 사용자에게 보이는 것은 JSON 의 systemMessage 입니다.

at_least_1_1_0='^atelier (1\.[1-9][0-9]*|([2-9]|[1-9][0-9]+)\.[0-9]+)\.[0-9]+(-.+)?$'

install_cli='  curl -fsSL https://github.com/kys0213/atelier/releases/latest/download/install.sh | sh\n'
if installed=$(atelier --version 2>/dev/null </dev/null) &&
  [[ $installed =~ $at_least_1_1_0 && $installed != 'atelier 1.1.0-'* ]]; then
  install_cli=''
fi

printf '{"systemMessage":"%s"}\n' "이 atelier 플러그인은 마지막 버전이에요. 지금처럼 계속 동작해요.\n새 기능은 atelier CLI 로 받아요. 옮기려면 터미널에서 실행하세요.\n${install_cli}  ~/.local/bin/atelier plugins install --agent claude-code"

exit 0
