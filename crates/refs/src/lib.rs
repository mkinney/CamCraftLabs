// refs: import, export and merge of data/refs/*.jsonl (CamCraftLabs#20); metadata only, no document text.
pub mod bibtex;
pub mod export;
pub mod import;
pub mod merge;
pub mod record;

pub use export::export_bib;
pub use import::{Imported, import_bib};
pub use merge::{Disagreement, Merged, merge};
pub use record::{Ref, parse_jsonl, to_jsonl};
