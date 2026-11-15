# Template — ADR

```md
# ADR NNNN — <title>

- **Status:** proposed | accepted | superseded by ADR-NNNN
- **Date:** <yyyy-mm-dd>
- **Iteration:** IT-___
- **Supersedes:** <ADR or —>

## Context
<The forces at play. What breaks or becomes ambiguous without a decision.>

## Decision
<The decision, stated as rules. Imperative mood.>

## Consequences
**Positive**
- <bullet>

**Negative**
- <bullet>

## Rules enforced
1. <testable rule an agent can follow without judgement>

## Rejected alternatives
| Alternative | Why rejected |
| --- | --- |
|  |  |
```

## Rules

1. One decision per ADR.
2. Accepted ADRs are immutable; change happens through a new ADR.
3. Every rule must be checkable by reading code, never by running it.
4. File name: `NNNN-kebab-title.md`.
