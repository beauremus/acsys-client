# Implementation Plan: ACSys GraphQL CLI and Library

**Branch**: `001-build-a-cli` | **Date**: 2025-09-15 | **Spec**: [./spec.md](./spec.md)
**Input**: Feature specification from `/specs/001-build-a-cli/spec.md`

## Execution Flow (/plan command scope)

```
1. Load feature spec from Input path
   → If not found: ERROR "No feature spec at {path}"
2. Fill Technical Context (scan for NEEDS CLARIFICATION)
   → Detect Project Type from context (web=frontend+backend, mobile=app+api)
   → Set Structure Decision based on project type
3. Evaluate Constitution Check section below
   → If violations exist: Document in Complexity Tracking
   → If no justification possible: ERROR "Simplify approach first"
   → Update Progress Tracking: Initial Constitution Check
4. Execute Phase 0 → research.md
   → If NEEDS CLARIFICATION remain: ERROR "Resolve unknowns"
5. Execute Phase 1 → contracts, data-model.md, quickstart.md, agent-specific template file (e.g., `CLAUDE.md` for Claude Code, `.github/copilot-instructions.md` for GitHub Copilot, or `GEMINI.md` for Gemini CLI).
6. Re-evaluate Constitution Check section
   → If new violations: Refactor design, return to Phase 1
   → Update Progress Tracking: Post-Design Constitution Check
7. Plan Phase 2 → Describe task generation approach (DO NOT create tasks.md)
8. STOP - Ready for /tasks command
```

## Summary

The project is to build a CLI and Python library to access streaming and one-off data from the ACSys GraphQL API using the Data Request Format (DRF) version 3, which includes support for various data sources. The core logic will be written in Rust and exposed as a CLI and a Python library using PyO3.

## Technical Context

**Language/Version**: Rust 1.90, Python 3.9
**Primary Dependencies**: `tokio`, `reqwest`, `pyo3`, `maturin`
**Storage**: N/A
**Testing**: `cargo test`, `pytest`
**Target Platform**: Linux, macOS, Windows
**Project Type**: single project
**Performance Goals**: 10,000 messages/sec per stream, <100ms p99 latency, ideally <33ms to meet the refresh rate of monitors
**Constraints**: CLI must be POSIX compliant.
**Scale/Scope**: Library for engineers and physicists for specialized data acquisition, not professional software developers.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

**Simplicity**:

- Projects: 1 (core library with two interfaces)
- Using framework directly? Yes
- Single data model? Yes
- Avoiding patterns? Yes

**Architecture**:

- EVERY feature as library? Yes
- Libraries listed: `acsys-client` (core logic)
- CLI per library: `acsys-cli` with `get` and `monitor` commands.
- Library docs: `llms.txt` format planned? No, but `GEMINI.md` is created.

**Testing (NON-NEGOTIABLE)**:

- RED-GREEN-Refactor cycle enforced? Yes
- Git commits show tests before implementation? Yes
- Order: Contract→Integration→E2E→Unit strictly followed? Yes
- Real dependencies used? Yes
- Integration tests for: new libraries, contract changes, shared schemas? Yes
- FORBIDDEN: Implementation before test, skipping RED phase. Yes

**Observability**:

- Structured logging included? Yes

**Versioning**:

- Version number assigned? 0.1.0
- BUILD increments on every change? Yes
- Breaking changes handled? Yes

## Project Structure

### Documentation (this feature)

```
specs/001-build-a-cli/
├── plan.md              # This file (/plan command output)
├── research.md          # Phase 0 output (/plan command)
├── data-model.md        # Phase 1 output (/plan command)
├── quickstart.md        # Phase 1 output (/plan command)
├── contracts/           # Phase 1 output (/plan command)
│   └── acsys.graphql
└── tasks.md             # Phase 2 output (/tasks command - NOT created by /plan)
```

### Source Code (repository root)

```
# Option 1: Single project (DEFAULT)
src/
├── lib.rs
├── main.rs
├── error.rs
└── model.rs

tests/
├── integration/
└── cli.rs
```

**Structure Decision**: Option 1

## Phase 0: Outline & Research

Completed. See [research.md](./research.md).

## Phase 1: Design & Contracts

Completed. See [data-model.md](./data-model.md), [contracts/acsys.graphql](./contracts/acsys.graphql), and [quickstart.md](./quickstart.md).

## Phase 2: Task Planning Approach

*This section describes what the /tasks command will do - DO NOT execute during /plan*

**Task Generation Strategy**:

- Load `.specify/templates/tasks-template.md` as base
- Generate tasks from Phase 1 design docs (contracts, data model, quickstart)
- Each contract → contract test task [P]
- Each entity → model creation task [P]
- Each user story → integration test task
- Implementation tasks to make tests pass

**Ordering Strategy**:

- TDD order: Tests before implementation
- Dependency order: Models before services before UI
- Mark [P] for parallel execution (independent files)

**Estimated Output**: 25-30 numbered, ordered tasks in tasks.md

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Using two languages (Rust and Python) | User preference and performance requirements | A single language would not satisfy both the preference for Rust and the need for a Python library. |

## Progress Tracking

*This checklist is updated during execution flow*

**Phase Status**:

- [x] Phase 0: Research complete (/plan command)
- [x] Phase 1: Design complete (/plan command)
- [x] Phase 2: Task planning complete (/plan command - describe approach only)
- [ ] Phase 3: Tasks generated (/tasks command)
- [ ] Phase 4: Implementation complete
- [ ] Phase 5: Validation passed

**Gate Status**:

- [x] Initial Constitution Check: PASS
- [x] Post-Design Constitution Check: PASS
- [x] All NEEDS CLARIFICATION resolved
- [x] Complexity deviations documented

---
*Based on Constitution v2.1.1 - See `/memory/constitution.md`*

