//! camcraft-audit: an MCP server over stdio (JSON-RPC 2.0, no SDK) with the
//! tools `audit_nc` and `audit_project`. Provenance: the public MCP
//! specification, revision 2025-06-18 (lifecycle, tools); the findings come
//! from nc-lint (CamCraftLabs#1) and the shared form (CamCraftLabs#34).

pub mod audit_nc;
pub mod audit_project;
pub mod files;
pub mod rpc;
mod setup_ops;
mod speeds;
pub mod tools;
