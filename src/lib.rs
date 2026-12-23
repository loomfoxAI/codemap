//! A code map for coding agents: symbols, call paths and dependents of a project, indexed on
//! this machine and served to agents over MCP so one `explore` call replaces a chain of searches
//! and file reads.
//!
//! A Rust port of the local mode of SpannerCG (Google, MIT), itself derived from CodeGraph
//! (Colby Mchenry, MIT). See README.md for what is ported and what is left out.
