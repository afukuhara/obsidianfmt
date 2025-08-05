# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

ObsidianFmt is a Rust-based formatter for Obsidian markdown files. The project is in early development stage.

## Development Commands

### Basic Commands
- **Build**: `cargo build`
- **Run**: `cargo run`
- **Test**: `cargo test`
- **Format**: `cargo fmt`
- **Lint**: `cargo clippy`

### Architecture Principles
- Adhere to Clean Architecture and SOLID principles
- Follow TDD (t-wada style test-driven development)
- Use Tidy First principle (Kent Beck)

## Development Process

### Git Workflow
- Commit after each completed task
- Follow Conventional Commits format for commit messages
- Example: `feat: add markdown parsing functionality`

### Quality Assurance
- Run `cargo fmt` before commits to ensure consistent formatting
- Run `cargo clippy` to catch common issues
- Ensure all tests pass with `cargo test`

### Code Review Focus Areas
- [ ] 行頭スペース保持 (preserve leading whitespace) functionality is correctly implemented
- [ ] New processing functions maintain leading whitespace
- [ ] Tests verify leading whitespace preservation
- [ ] All regression tests pass

## Project Structure
- `src/main.rs`: Entry point (currently basic "Hello, world!")
- Future structure will include modules for Obsidian file parsing and formatting
