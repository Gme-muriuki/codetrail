# turbofish

I got tired of cloning large Rust repos and spending two weeks reading code
that still didn't click.

Not because the code was bad. Not because I wasn't trying hard enough. But
because understanding a codebase isn't a reading problem — it's a navigation
problem. You don't need more access to the code. You need someone to hand you
a thread and say: *start here, for this reason, go there next.*

That's what this tool does.

---

## What it is

`turbofish` is a CLI that helps you onboard to unfamiliar codebases by
starting from a real GitHub issue and walking you through exactly the files
you need to understand — in order, with explanations, without the noise.

You pick an issue. The tool figures out which parts of the codebase are
relevant. It builds a guided tour: a sequence of stops (file, function, why
it matters). You navigate through them in your terminal, open files in your
editor, add notes, ask questions. By the end you understand the problem well
enough to take a first shot at fixing it.

It's built around one constraint that I think is load-bearing:
**start from an issue, not from the codebase**. The issue is the scope.
Everything outside that scope is noise until you need it.

---

## Status

Early. I'm building this in phases and the foundations are what's done right
now — the workspace structure, the data model, the interactive session
player. The AI-powered tour generation (the part that actually analyzes an
issue and figures out which files matter) is coming in Phase 3.

What works today:

- Hand-write a `tour.yaml` spec for an issue you already understand
- Navigate through it stop by stop in the terminal
- Open each file at the relevant line in `$EDITOR`
- Add notes to stops that persist in the tour spec
- Sharp terminal UI that doesn't look like it was designed by accident

What's coming:

- GitHub integration — `turbofish issues` lists live, scored, newcomer-friendly issues
- AI tour generation — give it an issue number, it figures out the relevant files
- Repo orientation — synthesizes blog posts, RFCs, talks into a mental model before you touch code
- Ad-hoc Q&A — ask questions in context during a tour without losing your place
- LSP integration — so your editor can consume tours natively

---

## The architecture

This is a Cargo workspace with four crates:

```
turbofish/
  tour-core/   — the engine. Pure library. No UI, no main, no println.
  tour-cli/    — the terminal interface. Thin layer over tour-core.
  tour-gui/    — coming later. Tauri.
  tour-lsp/    — coming later. tower-lsp.
```

The split matters. `tour-core` is the product. Everything else is just a
surface. When the LSP is built, it calls the same `session.advance()` and
`session.commit_note()` that the CLI calls. Nothing gets rewritten.

---

## Try it

```bash
git clone https://github.com/your-username/turbofish
cd turbofish
cargo run -p tour-cli -- start --issue 47
```

This runs the hand-written example tour for `a-mir-formality` issue #47.
It's a real issue — unsound where-clause elaboration — and the tour walks
you through the five files you'd need to understand to fix it.

To write your own tour for a different repo, drop a YAML file at
`.tour/<issue-number>.yaml`. The format is documented in
`examples/issue_47.yaml`.

---

## Tour spec format

```yaml
meta:
  repo: a-mir-formality
  issue: 47
  issue_title: "Elaboration unsound in where-clause edge case"
  generated_at: "2026-03-31"

stops:
  - id: stop-1
    file: src/elaborate/mod.rs
    symbol: elaborate_predicates
    lines: [84, 142]
    why: >
      The core of the elaboration pass. The bug lives here — the wf_check
      is skipped on the higher-ranked predicate branch.
    confidence: high
    confidence_reason: "Issue text + maintainer comment link here directly"
    links: [stop-2]
    notes: []
```

A tour spec is a plain YAML file. You can write one by hand, check it into
the repo, and other contributors can use it. That's the long-term idea —
repositories accumulate tours the way they accumulate documentation, except
these are actually useful for getting started.

---

## Why Rust

The tool is written in Rust for the obvious reason that the primary target
audience installs things with `cargo install`. But also because the
performance constraints are real — when this tool is indexing a 500k line
codebase and running an agentic traversal, I don't want to be debugging GC
pauses.

When it's ready for `cargo install`, it'll be here.

---

## Contributing

It's early enough that the most useful thing you can do is try it on a real
repo and tell me where it breaks. Issues and PRs are open.

If you write a tour spec for a well-known Rust repo and it's good, I'll
merge it into `examples/`.

---

Built by [your name] · MIT License