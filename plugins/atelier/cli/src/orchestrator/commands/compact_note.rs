//! `orchestrator compact-note` — the fixed compaction-preservation notice.
//! No stdin: this command's output never varies with input. The hooks
//! module calls it unconditionally from `session.compact` when
//! the compacting context is the main loop (`agentId` absent), and the
//! instruction text itself is what tells the summarizer whether an
//! orchestrator run was actually in progress.

pub fn instructions() -> String {
    "orchestrator 런이 진행 중이었다면, 이번 요약에 epic 브랜치 전체 이름, log_dir 경로, \
     log_dir 안의 작업 상태 파일(tasks.md) 경로, 담당 agent 이름, 진행 중인 worktree 경로, \
     정지 조건을 그대로 보존하고, 각 task 의 id 와 상태, 남은 작업을 참고용으로 옮겨 적으세요. \
     요약 뒤 첫 행동으로 다음도 적으세요: 작업 상태 파일이 있으면 파일을 읽어 요약의 상태 대신 \
     파일의 상태를 믿고, 파일이 없으면 요약의 상태를 git 의 브랜치 · 커밋과 대조한 뒤 파일을 \
     다시 만든다. orchestrator 런이 진행 중이 아니었다면 이 지시는 \
     무시하세요."
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instructions_are_nonempty_and_conditional() {
        let text = instructions();
        assert!(!text.trim().is_empty());
        assert!(text.contains("orchestrator 런이 진행 중이었다면"));
        assert!(text.contains("진행 중이 아니었다면"));
    }
}
