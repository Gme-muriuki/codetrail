# tour — A Guided Navigation Layer for Unfamiliar Codebases
### Design Document · v0.1 · The North Star

---

## Preamble

This document is written before the real architecture is locked. It exists to answer one
question with enough clarity that every future decision — architectural, implementation,
prioritization — can be traced back to it.

That question is: **what is `tour`, really?**

---

## The Problem With How Developers Onboard to Large Codebases

There is a consensus view of what onboarding to an unfamiliar codebase looks like:

- Clone the repo
- Read the README
- Run the tests
- Open the file tree and start reading

These are all reasonable things to do. None of them are wrong. But they share a common
assumption that nobody has made explicit, because once you make it explicit it looks
obviously incomplete:

> **Understanding a codebase is a reading problem.**

Everything in the current onboarding experience — documentation, file trees, IDE navigation,
even AI assistants — treats the problem as *access to information*. The assumption is that
if you can see the code, you will eventually understand it.

This assumption is false for large, complex codebases. A developer can spend three weeks
reading `rustc` and still not understand why the borrow checker is structured the way it
is, because the structural decisions are encoded not in any single file but in the
*relationships* between files, in historical context, in the reasoning that never made it
into the code. The information is all there. The developer cannot read their way to
understanding because what they are missing is not information — it is *orientation*.

`tour` starts from a different assumption:

> **Understanding a codebase is a navigation problem. The developer needs a guide,
> not a library.**

This is not a philosophical position. It has concrete engineering consequences, described
in detail below.

---

## The Thesis

Large codebases have five structural properties that make them resistant to unguided
exploration. These are not defects in the codebase or deficiencies in the developer —
they are intrinsic properties of how complex software systems grow and how human
cognition works.

These properties are:

1. **Orientation blindness** — the developer has no map. The file tree is a directory
   listing, not a conceptual structure. There is no artifact that answers "what is
   this system, in one paragraph that a smart outsider could understand?"

2. **Entry point ambiguity** — in a large codebase, everything is connected to
   everything. There is no obvious place to start that is not arbitrary. Starting
   at `main.rs` in `rustc` tells you almost nothing about the borrow checker.

3. **Relevance flooding** — when a developer finally finds the right area, they are
   surrounded by hundreds of related files, types, and functions, most of which are
   not relevant to the specific problem they are trying to solve. There is no signal
   distinguishing the five files that matter from the four hundred and ninety-five
   that do not.

4. **Context fragility** — the understanding the developer builds is local and
   fragile. They understand file A. They navigate to file B. By the time they have
   understood file C, the context from file A has faded. There is no persistent
   record of what they have learned, no way to rebuild the mental model after a
   break.

5. **Momentum collapse** — the developer encounters a concept they do not
   understand, follows it into a rabbit hole, follows another rabbit hole from
   there, and surfaces twenty minutes later having lost the thread of the original
   task entirely. There is no mechanism for staying on the path.

Every existing tool — documentation generators, IDE navigation, AI assistants — addresses
at most one of these properties, partially. None of them address the problem as a whole
because none of them have diagnosed it correctly.

**`tour` is a guided navigation layer for codebases.** It addresses orientation blindness
with synthesized mental models, entry point ambiguity by starting from real issues,
relevance flooding by identifying the specific files that matter for a specific task,
context fragility by maintaining a persistent annotated trail, and momentum collapse by
keeping the developer on a defined path with the ability to ask questions without leaving
it.

---

## The North Star

There is one experience that `tour` is designed to produce, and every design decision
should be evaluated against it:

A developer opens `a-mir-formality` for the first time. They have never seen the codebase.
They run `tour orient`. Within three minutes they have a clear mental model of what the
system is — not a summary of the README, but a synthesized understanding of the
conceptual architecture, the design decisions, and the vocabulary they will need.

They run `tour issues`. They see a list of actionable, live issues with enough context to
choose one intelligently. They pick one and run `tour start --issue 47`.

The tool tells them: here are the six files you need to understand, in this order, for
this reason. At each file, it explains what this code does and why it matters for the
issue. The developer navigates through the stops, opens files in their editor, adds notes,
asks questions. At the end, they understand the problem well enough to make a first
attempt at a fix.

The total time: under two hours. Without `tour`, the same developer would spend two weeks
reading code and still feel lost.

**That is the north star. Every feature either serves it or it doesn't.**

---

## The Five Navigation Layers

Each layer addresses one structural property of the onboarding problem. Together they
constitute what makes `tour` qualitatively different from existing tools.

---

### Layer 1: The Orientation Synthesizer
*Addressing orientation blindness*

**The gap in detail:**

A developer approaching an unfamiliar codebase has no conceptual map. The README exists,
but it was written for a specific audience (usually contributors who already know the
domain) and answers the wrong questions. The file tree is a filesystem artifact, not a
conceptual structure. The documentation, if it exists, explains individual components
without ever explaining the whole.

The result is that the developer starts reading code without a model of what the code is
supposed to be doing. Every file they read is a fact without a framework. Facts without
frameworks do not accumulate into understanding.

**What the layer does:**

Before any issue work, `tour orient` assembles a mental model of the repository from
external sources: the official documentation, blog posts and talks by the project authors,
RFCs and design discussions, cited papers, and the repository's own stated goals. It
synthesizes these into a structured briefing:

```
What this system is
  └─ One paragraph. No jargon. What problem does this solve, and why does it exist?

How it is structured conceptually
  └─ 3–4 big ideas. Not the file tree. The mental model.

The vocabulary
  └─ Terms the codebase uses that have specific meanings here.

Why it is designed this way
  └─ Key decisions and their stated rationale.

What a session looks like
  └─ How things flow through the system. What is the normal path?
```

This is not code analysis. It is research and synthesis. The AI reads Niko Matsakis'
blog posts about `a-mir-formality`, the RFC that motivated the formality project, the
recorded talks, the stated design goals — and produces a document that gives the
developer the context they need to read the code with comprehension rather than just
attention.

**Why this matters:**

Reading code without a mental model is like reading a novel in a language you understand
word-by-word but not idiomatically. Every sentence is parseable. Nothing accumulates.
The Orientation Synthesizer provides the idiom before the reading begins.

---

### Layer 2: The Issue Navigator
*Addressing entry point ambiguity*

**The gap in detail:**

In any sufficiently large codebase, everything is connected to everything. There is no
obvious place to start. Starting at the crate root tells you about module structure but
not about behavior. Following imports leads into the infrastructure, not the domain logic.
The developer needs an entry point that is not arbitrary — one that connects to something
they actually want to understand and accomplish.

The natural entry points for a developer who wants to contribute are the open issues. An
issue is not arbitrary: it describes a specific problem, in the context of how the system
is supposed to behave, with a concrete scope. But raw GitHub issues are not navigation
tools. They are reports, not guides.

**What the layer does:**

`tour issues` fetches open issues from the GitHub API and transforms them from reports
into navigation opportunities. For each issue, the layer computes:

**Freshness score** — a composite signal over recent activity:

```
Signals of a live issue:
  ● Maintainer commented in last 90 days
  ● No linked PR that already closed it
  ● No stale / wontfix labels
  ● Back-and-forth discussion (not just the original poster)
  ● Referenced in recent commit messages

Signals of a dead issue:
  ○ Last activity > 6 months ago
  ○ Original poster asking for updates with no reply
  ○ Linked PR is open but stale
  ○ Implicitly resolved by a recent breaking change
```

**Scope assessment** — is this issue tractable for a newcomer? Issues that require
deep architectural understanding are filtered or labeled differently from issues that
require understanding a specific subsystem.

**Discussion summary** — the comments on an issue often contain more signal than the
issue body itself. Maintainer comments clarifying scope, linking to relevant code, or
explaining why previous attempts failed are surfaced explicitly.

The output is not a raw list of issues. It is a curated set of navigation opportunities,
scored and summarized, that the developer can make an intelligent choice from.

**Why this matters:**

A developer who spends a week on an issue that was silently abandoned six months ago is
not just wasting time — they are having an experience that teaches them the wrong lesson
about contributing. The Issue Navigator eliminates this failure mode.

---

### Layer 3: The Relevance Engine
*Addressing relevance flooding*

**The gap in detail:**

The developer has chosen an issue. They know what the problem is. They have no idea where
in a 200,000-line codebase the relevant code lives. They could search for keywords, but
the keywords in the issue description may not match the identifiers in the code. They
could ask an AI assistant, but a generic assistant with no understanding of the codebase's
structure will often produce confident-sounding wrong file paths.

The core problem is that the connection between an issue description and the relevant code
is often *conceptual*, not *textual*. The issue mentions "elaboration of where-clauses"
and the relevant code is in `src/elaborate/mod.rs` — but that connection requires knowing
that the elaboration pass is what processes where-clauses, which requires understanding
the system's architecture, which the developer does not yet have.

**What the layer does:**

The Relevance Engine uses a two-stage retrieval architecture that addresses both the
textual and conceptual dimensions of the connection:

**Stage 1 — Embedding pre-filter:**
The issue text is embedded and queried against a pre-computed index of the codebase's
file chunks. This produces a set of candidate files — typically 15–25 — that have
surface-level similarity to the issue. This stage is cheap and fast.

**Stage 2 — Agentic traversal:**
An AI agent reads the issue, the candidate files, and the comments on the issue, then
navigates the codebase as a developer would: following imports, tracing type definitions,
reading referenced functions. The agent operates under a hard file-read budget (default:
15 reads) and emits a reasoning trace at each step.

The output of the traversal is a ranked set of stops — file + symbol + explanation +
confidence — that constitute the tour.

**Symbol-aware reads via tree-sitter:**

A naive traversal treats a "read" as reading an entire file. This is the wrong unit.
A 2,000-line file consumes 40–50% of Sonnet's context window in a single operation,
leaving almost no room for multi-file reasoning. The correct unit is a *symbol* —
a function, struct, impl block, or trait definition.

`tour` uses `tree-sitter` to parse files into a symbol index before the agent begins.
The agent's read operations are:

```
read_symbols(file)      → list of {name, kind, lines} for all top-level symbols
read_symbol(file, sym)  → just the body of that function or impl block (~50–200 tokens)
read_file(file)         → full file, reserved for small files (<150 lines) only
```

This changes the cost model significantly. Reading `elaborate_predicates` costs ~80
tokens instead of ~4,000. The budget of 15 becomes 15 *symbol reads*, not 15 *file
reads* — a dramatically more useful constraint.

The tree-sitter grammar for Rust is used for `.rs` files. For polyglot repos, the
agent falls back to `read_file` for languages without a configured grammar, with a
warning logged and the file's cost counted against the budget at full weight.

**Confidence transparency:**

Every stop in the generated tour carries a confidence level and a one-line justification:

```
stop-3: src/elaborate/mod.rs · elaborate_predicates
  confidence: high
  reason: "issue text explicitly names this module; maintainer comment links here directly"

stop-4: src/ty/relate.rs · relate_tys
  confidence: medium
  reason: "inferred from call chain — not explicitly referenced in issue"

stop-5: src/check/wf.rs · check_predicate_wf
  confidence: high
  reason: "this is the missing guard; the fix will need to call or extend this function"
```

This transparency is not cosmetic. It allows the developer to calibrate their trust in
each stop — to investigate medium-confidence stops more skeptically and to skip
low-confidence stops without guilt.

**Cost model:**

The Relevance Engine is the most expensive part of `tour`. The cost is bounded and
transparent:

- Default budget: 15 file reads per tour
- Cost estimate shown before the traversal runs
- `--dry-run` flag shows the traversal plan without executing it
- Model allocation: Haiku for navigation decisions, Sonnet for reasoning and explanation

Estimated cost per tour: $0.20–$0.40 for a well-scoped issue. This is shown to the user
before the traversal begins. The user decides whether the issue is worth the cost.

**Why this matters:**

A wrong tour is worse than no tour. A developer who follows a confidently-wrong tour
loses hours and may blame themselves rather than the tool. The combination of agentic
traversal (which produces higher-quality results than embedding similarity alone) and
confidence transparency (which allows the developer to sanity-check the output) is the
design's answer to this risk.

---

### Layer 4: The Session Engine
*Addressing context fragility*

**The gap in detail:**

Understanding is not a binary state that a developer achieves at a single moment. It is
built incrementally across many file reads, many tangents, many wrong turns. The problem
with unguided exploration is not just that the developer does not know where to go — it
is that the understanding they build as they go is not recorded. When they return to the
codebase after a break, or when they want to share their exploration with a colleague,
the understanding exists only in their head.

**What the layer does:**

The Session Engine maintains a persistent record of the developer's exploration:

- **The tour spec** (`tour.yaml`) — the ordered sequence of stops, with explanations,
  confidence levels, and inter-stop links. This is a machine-readable and human-editable
  artifact that can be committed to the repository, shared with colleagues, and reused.

- **User annotations** — notes attached to specific stops during the session. These are
  not transient: they persist across sessions and are associated with specific file
  locations. A note saying "this is where the bug is — the wf_check is missing on the
  HRTB path" is as valuable the next day as the moment it was written.

- **The repo cache** (`.tour/cache.db`) — the module structure, type index, and
  embedding vectors computed during the first tour. These are reused in subsequent tours
  against the same repository, dramatically reducing cost and latency. The cache is
  invalidated on `git pull`.

**The tour spec as a shareable artifact:**

A `tour.yaml` checked into a repository is something genuinely new: a curated,
issue-specific guide through the codebase written for the benefit of future contributors.
It is not documentation (which describes the whole) and not a PR (which describes a
change). It is a navigation artifact — the answer to "how do I understand this issue
enough to work on it?"

Repositories that accumulate curated tours become significantly more accessible to new
contributors. This is the long-term network effect that makes `tour` more than a personal
productivity tool.

**Why this matters:**

The developer who spent two hours understanding an issue with `tour` produces, as a
side effect of their exploration, an artifact that lets the next developer do the same
in thirty minutes. This compounding effect is what turns a useful tool into infrastructure.

---

### Layer 5: The Copilot Layer
*Addressing momentum collapse*

**The gap in detail:**

The developer is at stop 3. They are reading `elaborate_predicates`. They encounter a
type they do not recognize — `PredicateObligation`. They want to know what it is. Their
options: search the codebase (loses the stop context), ask an AI assistant (loses the
tour context), or continue reading without understanding (accumulates confusion).

None of these options are good. The developer needs to be able to ask a question *in
context* — with the current stop, the current issue, and the tour's accumulated
understanding as background — and get an answer that does not break the thread of their
exploration.

**What the layer does:**

`tour ask "what is PredicateObligation?"` answers the question in the context of the
current stop and the current issue:

```
PredicateObligation is a struct that wraps a predicate (a where-clause or trait bound)
together with the cause information explaining why it needs to hold. In this context —
the elaboration pass — it's what elaborate_predicates is producing: a list of these
obligations that will be sent to the trait solver.

For issue #47, the relevant field is `predicate.kind()` — specifically the case where
the kind is a HigherRankedType (a `for<'a>` bound). That's the path where the
wf_check is currently skipped.

This is connected to stop 5 (check_predicate_wf), which is where that check
should happen.
```

This is not a generic AI answer. It is a contextually grounded answer that knows where
the developer is, what they are trying to accomplish, and what they have already seen.
It does not break the thread — it deepens it.

The Copilot Layer can also extend the tour on demand. If the developer's question
reveals that a stop was missed, the layer can propose adding it:

```
"Where is PredicateObligation defined?" — extends the tour with a new stop at
src/infer/obligation.rs
```

**Why this matters:**

Momentum is not a soft concern. A developer who loses the thread of their exploration
and cannot recover it efficiently will give up. The Copilot Layer is the mechanism that
keeps the developer on the path when they encounter the inevitable obstacles.

---

## File Structure

tour/
├── Cargo.toml                  ← workspace root
│
├── tour-core/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs              ← public API surface, re-exports
│       ├── error.rs            ← TourError (thiserror)
│       ├── spec.rs             ← TourSpec, Stop, Confidence, Note types
│       ├── session.rs          ← Session state machine, pure logic
│       ├── cache.rs            ← SQLite (stub for now, real in Phase 3)
│       └── config.rs           ← .tour/config.toml types
│
├── tour-cli/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs             ← entry point, anyhow, CLI dispatch
│       ├── cli.rs              ← clap definitions
│       └── tui/
│           ├── mod.rs          ← run(), event loop
│           ├── render.rs       ← all ratatui rendering
│           └── input.rs        ← keypress handling
│
├── tour-gui/
│   ├── Cargo.toml              ← stub, [lib] empty for now
│   └── src/
│       └── lib.rs              ← // coming later
│
└── tour-lsp/
    ├── Cargo.toml              ← stub, [lib] empty for now
    └── src/
        └── lib.rs              ← // coming later

## Architecture

### Design Principles

Four principles govern every architectural decision in `tour`:

**P1 — Issue-as-entry-point is load-bearing.**
The constraint that exploration begins from a specific issue — not from a generic "understand
this codebase" goal — is not a feature. It is the mechanism that makes the tool tractable.
Every design decision must preserve this constraint. Features that generalize away from it
should be evaluated skeptically.

**P2 — Transparency over confidence.**
A wrong tour shown confidently is worse than a correct tour shown tentatively. Every
AI-generated artifact — tour specs, stop explanations, orientation summaries — must expose
its reasoning and confidence level. The developer is always the final judge; the tool
provides evidence, not verdicts.

**P3 — Composability with the existing workflow.**
`tour` is a CLI tool that works alongside `$EDITOR`, `rg`, `fzf`, `gh`, and `cargo`.
It does not attempt to replace these tools. It provides the navigation layer that these
tools lack. Every design decision should make `tour` more composable, not less.

**P4 — Cost is a first-class concern.**
The developer brings their own API key (BYOK) in the initial release. Burning it on a
poor traversal destroys trust faster than any bug. Cost estimates must be shown before
expensive operations. Budgets must be configurable and enforced. The repo cache is not
optional — it is the mechanism that makes repeat use affordable.

---

### Component Architecture

```
                    ┌─────────────────────────────────────────┐
                    │              tour CLI                    │
                    │   (clap subcommands, ratatui TUI)        │
                    └───────────────┬─────────────────────────┘
                                    │
                    ┌───────────────▼─────────────────────────┐
                    │           tour engine                    │
                    │                                          │
                    │  ┌──────────┐  ┌──────────┐             │
                    │  │  spec    │  │ session  │             │
                    │  │ (types)  │  │ (state)  │             │
                    │  └──────────┘  └──────────┘             │
                    │                                          │
                    │  ┌──────────┐  ┌──────────┐             │
                    │  │  cache   │  │  github  │             │
                    │  │(SQLite)  │  │   (API)  │             │
                    │  └──────────┘  └──────────┘             │
                    │                                          │
                    │  ┌──────────────────────────┐           │
                    │  │       traversal           │           │
                    │  │  (embed → agent → spec)   │           │
                    │  └──────────────────────────┘           │
                    └───────────────┬─────────────────────────┘
                                    │
                    ┌───────────────▼─────────────────────────┐
                    │         external services                │
                    │  Anthropic API  ·  GitHub API  ·  Web   │
                    └─────────────────────────────────────────┘
```

The CLI and the engine are cleanly separated. The TUI (`tui.rs`) calls into the engine
and renders its state — it does not touch the filesystem, the network, or the AI directly.
This separation means that a future web interface, LSP integration, or IDE plugin can
use the same engine without inheriting the TUI.

---

### Async Architecture

`tour` uses `tokio` from the start. The rationale:

- The GitHub API, the Anthropic API, and web search for orientation are all network
  operations that must not block the UI.
- The agentic traversal is a long-running operation (potentially 30–90 seconds for a
  complex issue) that must run in the background while the UI remains responsive.
- The repo cache must be written without blocking the session.

The architecture is:

```
tokio runtime
  ├── async task: agentic traversal (long-running, reports progress over channel)
  ├── async task: GitHub API calls
  ├── async task: cache writes (off critical path)
  └── sync thread: ratatui TUI event loop
        ↑ receives updates via mpsc channel
        ↑ sends commands via mpsc channel
```

The TUI event loop is synchronous — ratatui and crossterm work synchronously — but it
communicates with the async tasks through channels. The developer sees a live progress
indicator while the traversal runs, not a frozen screen.

---

### Persistence

`tour` uses SQLite (via `rusqlite`) as its local store. The store lives at
`.tour/tour.db` in the repository root.

The rationale for SQLite over flat files:

- **Queryable**: "show me all notes I've added to files in `src/elaborate/`" is a
  SQL query, not a filesystem traversal.
- **Concurrent-safe**: multiple tour sessions (different terminal windows) can read
  without conflict.
- **Durable**: notes and cache survive process crashes.
- **Single file**: `.tour/tour.db` can be gitignored as a single entry.

Schema:

```sql
-- Pre-computed repository structure, invalidated on HEAD change
CREATE TABLE repo_cache (
  repo_root TEXT NOT NULL,
  git_head  TEXT NOT NULL,
  file_path TEXT NOT NULL,
  symbols   TEXT,           -- JSON: [{name, kind, line_start, line_end}]
  embedding BLOB,           -- f32[] binary
  indexed_at INTEGER NOT NULL,
  PRIMARY KEY (repo_root, git_head, file_path)
);

-- Generated and hand-written tour specs
CREATE TABLE tour_specs (
  id         TEXT PRIMARY KEY,  -- UUID
  repo_root  TEXT NOT NULL,
  issue_num  INTEGER,
  spec_yaml  TEXT NOT NULL,     -- canonical YAML representation
  created_at INTEGER NOT NULL,
  model      TEXT,
  cost_usd   REAL
);

-- In-progress traversal state — survives process crashes and network failures.
-- If a traversal is interrupted after 8 of 15 reads, the next run resumes
-- from the checkpoint rather than restarting and re-spending the same budget.
CREATE TABLE traversal_checkpoints (
  id              TEXT PRIMARY KEY,  -- UUID, matches eventual tour_spec id
  repo_root       TEXT NOT NULL,
  issue_num       INTEGER NOT NULL,
  reads_completed INTEGER NOT NULL DEFAULT 0,
  reads_budget    INTEGER NOT NULL DEFAULT 15,
  tokens_spent    INTEGER NOT NULL DEFAULT 0,
  agent_state     TEXT NOT NULL,     -- JSON: accumulated reasoning + visited symbols
  candidates_json TEXT NOT NULL,     -- JSON: pre-filter candidates list
  status          TEXT NOT NULL,     -- 'in_progress' | 'completed' | 'failed'
  started_at      INTEGER NOT NULL,
  updated_at      INTEGER NOT NULL
);

-- User annotations, persisted across sessions
CREATE TABLE notes (
  id         TEXT PRIMARY KEY,
  spec_id    TEXT NOT NULL REFERENCES tour_specs(id),
  stop_id    TEXT NOT NULL,
  text       TEXT NOT NULL,
  created_at INTEGER NOT NULL
);

-- GitHub issue metadata cache (TTL: 1 hour)
CREATE TABLE issue_cache (
  repo       TEXT NOT NULL,
  issue_num  INTEGER NOT NULL,
  data_json  TEXT NOT NULL,
  cached_at  INTEGER NOT NULL,
  PRIMARY KEY (repo, issue_num)
);
```

---

### Model Allocation

Not every operation requires the same model. The cost of the tool depends heavily on
using cheaper models where the task permits:

| Task | Model | Rationale |
|---|---|---|
| Embedding generation | API or local | Batch, cheap |
| Traversal navigation ("follow this import?") | Haiku | Simple yes/no decision |
| Issue freshness classification | Haiku | Lightweight classification |
| File relevance scoring in pre-filter | Haiku | Pre-filter, not final answer |
| Tour structure generation | Sonnet | Quality matters — this is the output |
| Per-stop explanations | Sonnet | User-facing prose |
| Orientation synthesis | Sonnet | Complex synthesis across many sources |
| Ad-hoc Q&A during tour | Sonnet | Open-ended, needs depth |

---

## Data Model

### The Tour Spec

The tour spec is the central artifact of `tour`. It is the output of the Relevance Engine,
the input to the Session Engine, and the shareable record of a successful exploration.

```yaml
meta:
  repo: a-mir-formality
  issue: 47
  issue_title: "Elaboration unsound in where-clause edge case"
  generated_at: "2026-03-31"
  model: claude-sonnet-4-6          # null for hand-written tours
  cost_usd: 0.28                     # null for hand-written tours

stops:
  - id: stop-1
    file: src/lib.rs
    symbol: null                     # null = whole-file overview
    lines: [1, 40]
    why: >
      Entry point. Understand the module layout before going deeper.
      The three modules relevant to this issue are: elaborate, ty, check.
    confidence: high
    confidence_reason: "Standard entry point heuristic"
    links: [stop-2]                  # stops this one leads to
    notes: []                        # user annotations (appended during session)

  - id: stop-2
    file: src/elaborate/mod.rs
    symbol: elaborate_predicates
    lines: [84, 142]
    why: >
      The core of the elaboration pass. The unsoundness from issue #47
      originates here: the wf_check is skipped on the HRTB path.
    confidence: high
    confidence_reason: "Issue text explicitly names this module"
    links: [stop-3, stop-4]
    notes: []
```

The `links` field describes the conceptual graph of the tour — which stops motivate which
others. In M1, navigation is linear. In later milestones, the graph structure enables
branching tours where the developer can choose their own path.

---

## CLI Surface

### Subcommands

| Command | Description | Key flags |
|---|---|---|
| `tour init <repo>` | Set up `.tour/` config for a repo | `--local` |
| `tour orient` | Phase 1: synthesize external docs into a mental model | `--refresh` |
| `tour issues` | List actionable issues with freshness scores | `--label`, `--min-freshness` |
| `tour start --issue N` | Run traversal + begin interactive session | `--budget N`, `--dry-run` |
| `tour open` | Open current stop in `$EDITOR` at the relevant line | |
| `tour ask "..."` | Ask a question in the context of the current stop | |
| `tour note "..."` | Attach an annotation to the current stop | |
| `tour status` | Show current stop, progress, cost so far | |
| `tour export` | Write current tour to `tour.yaml` for sharing | `--format json` |

### A complete session

```bash
# One-time setup
$ tour init a-mir-formality

# Get oriented (Phase 1)
$ tour orient
  Searching: Niko Matsakis a-mir-formality design...
  Fetching: rustc-dev-guide MIR formalism...
  Synthesizing...

  a-mir-formality is a formal model of Rust's type system, written in
  Racket with a Rust layer on top. Its goal is to make the type system
  rules precise enough to prove soundness properties...
  [saved to .tour/orient.md]

# Find an issue (Phase 2)
$ tour issues --label "good first issue" --min-freshness 70
  #47  Elaboration unsound in where-clause edge case  freshness: 91
  #52  Missing test for NLL corner case               freshness: 84
  #61  elaborate module is undocumented               freshness: 72

# Start a tour (Phase 3)
$ tour start --issue 47
  Analyzing issue #47...
  Pre-filtering codebase... 18 candidates found
  Agentic traversal (budget: 15 reads)...

  Estimated cost: ~$0.28. Proceed? [y/N] y

  Traversal complete. 7 stops generated.
  ▸ Stop 1 / 7 — src/lib.rs
```

---

## Implementation Plan

### M1 — Tour Player (complete)

The interactive session engine. `tour.yaml` is hand-written. No AI, no network. Validates
the core UX loop.

Deliverables:
- `spec.rs` — TourSpec, Stop, Confidence types
- `session.rs` — state machine (cursor, mode, notes)
- `tui.rs` — ratatui interface with sharp, structured aesthetic
- `examples/amir_issue_47.yaml` — hand-written test tour

---

### M2 — GitHub Integration

Connect the issue discovery flow to real data.

Deliverables:
- `github.rs` — async GitHub API client
- `tour issues` command with freshness scoring
- Issue cache in SQLite (TTL: 1 hour)
- Filter by label, minimum freshness score

---

### M3 — AI Tour Generation

The first version of the Relevance Engine. Hard-coded to `a-mir-formality` initially.

Deliverables:
- `traversal.rs` — embedding pre-filter + agentic traversal
- Cost estimate before run, `--dry-run` flag
- Confidence levels and reasoning on every stop
- Repo cache (SQLite) persisting embeddings and module structure
- `tour start --issue N` generates a real tour spec and plays it

---

### M4 — Orientation Synthesizer

The phase 1 experience. Solves the "a-mir-formality doesn't click" problem.

Deliverables:
- `orient.rs` — web search + synthesis pipeline
- `tour orient` command
- Output saved to `.tour/orient.md`
- Refresh on `--refresh` flag

---

### M5 — Copilot Layer + Generalization

Ad-hoc Q&A during sessions. Generalize beyond `a-mir-formality`.

Deliverables:
- `tour ask` command — contextual Q&A with stop + issue context
- Tour extension: `ask` can propose new stops
- Second test repo to validate generalization
- Note persistence to SQLite

---

### M6 — Public Release (BYOK)

`cargo install tour`. Real users, real feedback.

Deliverables:
- Clean `cargo install` experience
- BYOK setup documentation
- README that answers "why doesn't every tool do this?"
- Issue tracker open for feedback

---

## Open Questions

Decisions that must be made before M3:

1. **Embedding privacy.** Sending code to the Anthropic API raises legitimate concerns
   for developers working on proprietary codebases. Options: (a) local embeddings via
   Ollama, no network egress; (b) API embeddings with explicit opt-in and clear
   documentation; (c) both, user-configurable.

2. **Polyglot repos.** `a-mir-formality` mixes Racket and Rust. The agentic traversal
   needs a policy for how to handle files in unsupported languages — skip them, warn,
   or attempt partial analysis.

3. **Tour quality measurement.** A wrong tour is worse than no tour. Before the AI
   pipeline can be iterated on, there needs to be a way to measure "was this tour good?"
   Options: (a) compare against hand-written gold-standard tours; (b) user ratings per
   stop; (c) measure deviation (did the user follow the tour or skip stops?).

4. **Graceful traversal degradation.** What happens when the agent hits a symbol it
   cannot resolve — macro-generated code, FFI boundaries, missing dependencies? The
   tool must fail informatively, not silently.

---

## Risks

| Risk | Severity | Mitigation |
|---|---|---|
| Tour quality variance | High | Confidence + reasoning at every stop. Hand-validate first 10 generated tours against known issues. |
| Hallucinated file paths | High | Agent reads actual files — paths come from the filesystem, not generation. Pre-filter ensures candidates exist. |
| Cost surprise | Medium | Hard cap on file reads. Estimate shown before run. `--dry-run` flag. Conservative default budget. |
| Issue-to-code mapping failure | Medium | Agentic traversal as fallback for vague issues. Low-confidence warning surfaced clearly. |
| Repo cache staleness | Low | Invalidate on git HEAD change. Warn if cache age exceeds threshold. |
| BYOK friction | Low | Good setup documentation. Hosted path planned for post-M6. |

---

## What Success Looks Like

**Technical success:** All five navigation layers implemented, tested, and shipped. A
developer unfamiliar with `a-mir-formality` can go from clone to first-contribution
attempt in under two hours. Tour generation cost stays below $0.50 for 95% of issues
on the repos tested.

**Portfolio success:** An engineer reading this codebase understands what it is, why it
exists, and why the design decisions were made the way they were — without asking
questions. The code and the design document tell the same story.

**Conceptual success:** Someone uses `tour` for the first time, navigates through their
first generated tour, and says: "why doesn't every codebase have this?" That reaction
is the signal that the thesis landed.

---

---

## Appendix A: The Behavioral Assumption

Before any architecture discussion, there is one assumption the entire product rests on
that has not yet been validated:

> **Do developers actually follow guided paths? Or do they immediately deviate?**

If developers consistently skip stops, reorder them, or abandon the tour to explore
freely, the guided navigation model collapses — not because the tours are wrong, but
because the mental model of how developers work is wrong.

M1 is the validation instrument for this assumption. When using the hand-written tour
on a real issue, the right question to ask is not "was the tour correct?" but "did I
follow it?" Deviation patterns are signal. If you skip stop 3 every time, stop 3 is
either wrong or at the wrong position. If you abandon the tour entirely after stop 2,
the stop granularity may be too coarse.

This behavioral data, gathered from real use before M3 AI generation is built, is the
most important input to the product's design. No amount of architecture can substitute
for it.

---

## Appendix B: What Good and Bad Tours Look Like

The most important risk in `tour` is not a wrong tour — it is a *plausible* wrong tour.
A tour with every stop marked low-confidence is obviously suspect. A tour with five
correct stops and one wrong stop marked high-confidence sends the developer in the
wrong direction for hours while they assume the fault is their own understanding.

This appendix concretizes what success and failure look like. It is the benchmark
against which generated tours should be evaluated.

### A good tour

```yaml
# Repo: a-mir-formality  ·  Issue #47: Elaboration unsound in where-clause edge case

stops:
  - id: stop-1
    file: src/lib.rs
    why: >
      Establish module layout. The three modules relevant to this issue
      are elaborate, ty, and check. Everything else is out of scope.
    confidence: high
    confidence_reason: "Standard entry point; modules explicitly referenced"

  - id: stop-2
    file: src/elaborate/mod.rs
    symbol: elaborate_predicates
    lines: [84, 142]
    why: >
      Core elaboration logic. This function expands where-clauses into
      obligations. The bug is here: the wf_check is not invoked on the
      higher-ranked (HRTB) predicate branch.
    confidence: high
    confidence_reason: "Issue text + maintainer comment explicitly reference elaboration"

  - id: stop-3
    file: src/ty/predicate.rs
    symbol: PredicateKind
    lines: [1, 120]
    why: >
      Defines predicate variants. The relevant case is HigherRanked,
      which corresponds to for<'a> bounds. The bug only occurs on
      this branch.
    confidence: high
    confidence_reason: "Type required to understand branching logic in stop-2"

  - id: stop-4
    file: src/check/wf.rs
    symbol: check_predicate_wf
    lines: [30, 95]
    why: >
      The well-formedness guard. Every other elaboration path calls this
      function. The higher-ranked path does not. This is the fix site.
    confidence: high
    confidence_reason: "Referenced indirectly via all other branches in stop-2"

  - id: stop-5
    file: tests/elaboration.rs
    symbol: test_hrtb_edge_case
    why: >
      Failing test demonstrating the bug. The fix should make this pass.
    confidence: medium
    confidence_reason: "Located via test search; not linked in issue"
```

What makes this good: tight scope, clear causal chain, every stop answers "why am I
here?", confidence is honest. At the end the developer can say "I know where the bug
is and what to try."

### A bad tour

```yaml
# Same repo, same issue — but generated from weak signals

stops:
  - id: stop-1
    file: src/lib.rs
    why: "Entry point of the crate. Contains module declarations."
    confidence: high

  - id: stop-2
    file: src/ty/mod.rs
    symbol: Ty
    why: "Types are central to the system and where-clauses operate over types."
    confidence: medium
    confidence_reason: "Keyword match: 'type' and 'where-clause'"

  - id: stop-3
    file: src/ty/relate.rs
    symbol: relate_tys
    why: "This function relates types and may be involved in predicate evaluation."
    confidence: low
    confidence_reason: "Inferred connection to type system"

  - id: stop-4
    file: src/infer/mod.rs
    why: "Type inference may play a role in elaborating predicates."
    confidence: low
    confidence_reason: "General relevance to type system"

  - id: stop-5
    file: src/elaborate/mod.rs
    symbol: elaborate_predicates
    why: "This function likely elaborates predicates and may be related to the issue."
    confidence: medium
    confidence_reason: "Keyword match: 'elaborate'"
```

What makes this bad: thematically related but not causally connected. There is no
story — no explanation of where the bug is, why it happens, or how the pieces
connect. The correct file (`elaborate/mod.rs`) appears fifth, after four irrelevant
stops. The developer opens files, sees no connection, and loses trust in the tool.

### The dangerous middle — the worst case

The worst case is not the obviously bad tour above. It is a mostly-correct tour with
one wrong high-confidence stop:

```yaml
  - id: stop-4
    file: src/elaborate/mod.rs
    why: >
      The bug is caused by incorrect handling of lifetime substitution
      in the elaboration pass.
    confidence: high
```

This stop identifies the correct file but the wrong cause. The developer spends hours
looking for a lifetime substitution issue that does not exist, because the stop was
plausible, specific, and marked high-confidence.

**This failure mode — plausible, specific, wrong — is the primary trust risk.**
The mitigations are: always show the reasoning behind the confidence score (so the
developer can evaluate it, not just accept it), and build a corpus of hand-validated
gold-standard tours for the initial test repos so the AI pipeline can be calibrated
against known-good output before release.

---

*This document is the north star. When in doubt, come back here.*
