// refs: import, export, merge and audit of data/refs/*.jsonl, and a folder of PDFs into records
// (CamCraftLabs#20); the PDF import reads the document's own metadata first, with the identifiers
// and a title fallback from the pages.
pub mod audit;
pub mod bibtex;
pub mod cmap;
pub mod export;
pub mod import;
pub mod import_pdf;
pub mod inflate;
pub mod merge;
pub mod pdftext;
pub mod record;

mod auditchecks;
mod fold;
mod identifiers;
mod pdf;
mod pdfparse;
mod pdfstream;
mod xmp;

pub use audit::{Finding, audit_text};
pub use export::export_bib;
pub use import::{Imported, import_bib};
pub use import_pdf::{PdfImported, import_pdf_bytes, import_pdf_bytes_noted, import_pdf_folder};
pub use merge::{Disagreement, Merged, merge};
pub use pdf::{Document, Page};
pub use record::{Ref, parse_jsonl, to_jsonl};
