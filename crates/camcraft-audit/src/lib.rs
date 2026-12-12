//! camcraft-audit: an MCP server over stdio (JSON-RPC 2.0, no SDK) with the
//! tools `audit_nc`, `audit_project` and `audit_toolpath`. Provenance: the
//! public MCP specification, revision 2025-06-18 (lifecycle, tools); the
//! findings come from nc-lint (CamCraftLabs#1), cl-check
//! (CamCraftLabs#21) and the shared form (CamCraftLabs#34).

pub mod audit_nc;
pub mod audit_project;
pub mod audit_toolpath;
mod cached;
mod envelope;
pub mod files;
mod heights;
mod machine;
mod nc;
mod op_rules;
mod posted;
mod program_checks;
mod rapids;
pub mod rpc;
mod sanity;
mod setup_ops;
pub mod sheet;
mod speeds;
pub mod tools;
