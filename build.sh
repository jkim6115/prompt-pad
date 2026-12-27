#!/bin/bash
# 실행 파일 이름은 반드시 code여야 한다.
# Claude Code가 이 이름을 별도 창 편집기로 알아보고 대화 화면을 그대로 둔다.
set -e
cd "$(dirname "$0")"
mkdir -p bin
swiftc -O PromptPad.swift -o bin/code
