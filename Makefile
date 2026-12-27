.PHONY: help setup build test validate validate-ci validate-graph validate-threshold detect clean skilleval

BINARY := bin/validate
SKILLEVAL := bin/skilleval

# 기본 타겟
help:
	@echo "사용 가능한 명령어:"
	@echo ""
	@echo "  make setup           Git hooks 설치 (클론 후 최초 1회)"
	@echo "  make build           Go 바이너리 빌드"
	@echo "  make test            Go 테스트 실행"
	@echo "  make validate        플러그인 검증 (전체)"
	@echo "  make validate-ci     CI용 검증 (버전 제외)"
	@echo "  make validate-specs  스펙 검증만"
	@echo "  make validate-paths  경로 검증만"
	@echo "  make validate-arch   아키텍처 검증만 (레이어 의존성, 유사도, 책임)"
	@echo "  make validate-graph  결정 그래프 검사 (orchestrator SKILL.md + references)"
	@echo "  make validate-threshold  작은 작업 기준의 정의와 사본 대조"
	@echo "  make skilleval ARGS=\"...\"  스킬 트리거 측정 (claude 호출, 수동)"
	@echo "  make detect          변경된 패키지 감지"
	@echo "  make detect-from REF=<ref>  특정 ref 기준 변경 감지"
	@echo "  make clean           빌드 결과물 정리"
	@echo ""
	@echo "예시:"
	@echo "  make build && make validate"
	@echo "  make detect"
	@echo "  make detect-from REF=develop"

# Git hooks 설치
setup:
	@echo "Installing git hooks..."
	@cp scripts/hooks/* .git/hooks/
	@chmod +x .git/hooks/*
	@echo "✓ Git hooks installed"

# Go 빌드
build:
	@echo "Building validate tool..."
	@mkdir -p bin
	@cd tools/validate && go build -o ../../$(BINARY) .
	@echo "Built: $(BINARY)"
	@echo "Building skilleval tool..."
	@cd tools/skilleval && go build -o ../../$(SKILLEVAL) .
	@echo "Built: $(SKILLEVAL)"

# Go 테스트
test:
	@echo "Running tests..."
	@cd tools/validate && go test -v ./...
	@cd tools/skilleval && go test -v ./...

# 검증 (바이너리가 없으면 빌드)
validate: $(BINARY)
	@./$(BINARY) .

validate-specs: $(BINARY)
	@./$(BINARY) --specs-only .

validate-paths: $(BINARY)
	@./$(BINARY) --paths-only .

validate-versions: $(BINARY)
	@./$(BINARY) --versions-only .

validate-arch: $(BINARY)
	@./$(BINARY) --arch-only .

# 결정 그래프 상시 검사 (orchestrator) — plans/atelier/11-orchestrator-lean.md §9-e, .claude/rules/decision-graph.md
validate-graph:
	@bash scripts/check-decision-graph.sh plugins/atelier/skills/orchestrator

# 작은 작업 기준 — orchestrator description(정의)과 전역 CLAUDE.md 원본(사본)의 수치 대조
validate-threshold:
	@bash scripts/check-small-work-threshold.sh

# CI용 검증 (버전 검증 제외 - 머지 시점에 자동 범프)
validate-ci: $(BINARY)
	@./$(BINARY) --skip-versions .
	@$(MAKE) validate-graph
	@$(MAKE) validate-threshold

$(BINARY):
	@$(MAKE) build

$(SKILLEVAL):
	@$(MAKE) build

# 스킬 트리거 측정 (claude 를 실제로 호출하므로 CI 가 아니라 수동 실행용)
skilleval: $(SKILLEVAL)
	@./$(SKILLEVAL) $(ARGS)

# 변경 감지
detect:
	@./scripts/detect-changes.sh main

detect-from:
	@./scripts/detect-changes.sh $(REF)

# 변경된 패키지만 검증
validate-changed: $(BINARY)
	@for pkg in $$(./scripts/detect-changes.sh main); do \
		echo "Validating $$pkg..."; \
		./$(BINARY) $$pkg || exit 1; \
	done

# 정리
clean:
	rm -rf bin/
	rm -rf node_modules/
