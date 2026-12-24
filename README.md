# codemap

A code map for coding agents. It indexes a project's symbols, call paths and dependents on this
machine and serves them to agents over MCP, so an agent answers "how does X work" with one
`explore` call instead of a chain of searches and file reads.

This is a Rust port of the local mode of [SpannerCG](https://github.com/cloudspannerecosystem/spannercg)
(MIT), which is derived from [CodeGraph](https://github.com/colbymchenry/codegraph) (MIT). Both
copyright notices are kept in [LICENSE](LICENSE) and in the header of every ported file.

Loomfox uses it two ways: the app links the crate to index projects and show their state, and the
`loomfox` CLI exposes it as `loomfox map …`, including `loomfox map serve --mcp`, the server agents
launch.

## Scope

Ported from SpannerCG:

- The tree-sitter extraction kernel (already Rust upstream), without its Node binding.
- Cross-file resolution: imports, path aliases, Go modules, workspace packages, name matching.
- The SQLite store, graph traversal, search and the `explore` answer.
- An MCP server over stdio with `explore`, `node`, `callers` and `search`.
- Incremental catch-up by file hash and a file watcher.

Left out: Cloud Spanner and Spanner Omni, the team registry, setup, installers, the dashboard,
self-update, telemetry and the background daemon.

## Status

Shelved on 2026-12-24, before the port started. This repository is archived.

Before porting, we measured SpannerCG 0.1.19 as it is, with Claude Code (Opus 5.5, read-only
tools) answering written code questions with and without it. Every question ran three times per
setup and was graded against an answer key.

| Repository | Files | Runs | Tokens with SpannerCG |
| --- | --- | --- | --- |
| Three of our own repos | 43 to 640 | 180 | +2% |
| microsoft/vscode | 21,759 | 90 | +36% (CLI install), +28% (CLI install without the prompt hook) |
| microsoft/vscode, Claude Code plugin | 21,759 | 30 | +62% (+38% without the plugin's fixed skill context) |

Answers were equally correct in every setup. Claude Code already finds code cheaply with plain
search, even in a large repository. The plugin's skill got the agent to call `explore` in 26 of 30
runs and cut turns from 7 to 5.5, but each `explore` answer is large enough that tokens still went
up: using the map more made it cost more. Indexing vscode also took 3 minutes, 6.5 GB of memory and 2.35 GB of disk.

A port that behaves the same would not save tokens, so we stopped here.
