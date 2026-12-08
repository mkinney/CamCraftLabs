// Tests for `refs import-pdf`: a folder of PDFs into refs records, from the document's own
// metadata and first pages; the fixtures are hand-written PDFs with our own invented text
// (tests/support). CamCraftLabs#20.

mod support;

use refs::import_pdf::{import_pdf_bytes, import_pdf_bytes_noted, import_pdf_folder};
use support::{Spec, make_pdf, write_folder};

const ARTICLE_LINES: &[&str] = &[
    "Journal of Toolpath Research 12 (3) 2024 33-41",
    "doi:10.1234/labs.2024.001",
    "Scallop height in ball-end milling of curved pockets",
    "A. Researcher and B. Scholar",
];

const PREPRINT_LINES: &[&str] = &[
    "arXiv:2401.00001v2 [cs.CG] 3 Jan 2024",
    "Trochoidal milling of deep pockets with a ball-nose cutter",
    "Mika Laboratory and Sage Example",
];

const BOOK_LINES: &[&str] = &[
    "Handbook of Toolpath Computation",
    "ISBN 978-3-030-12345-1",
    "Demo Academic Press, 2023",
];

fn xmp(
    title: Option<&str>,
    creators: Option<&str>,
    publisher: Option<&str>,
    date: Option<&str>,
) -> String {
    let mut s = String::from(
        "<?xpacket begin=\"\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n<rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n",
    );
    if let Some(t) = title {
        s += &format!(
            "<dc:title><rdf:Alt><rdf:li xml:lang=\"x-default\">{t}</rdf:li></rdf:Alt></dc:title>\n"
        );
    }
    if let Some(c) = creators {
        s += &format!("<dc:creator><rdf:Seq>{c}</rdf:Seq></dc:creator>\n");
    }
    if let Some(p) = publisher {
        s += &format!("<dc:publisher>{p}</dc:publisher>\n");
    }
    if let Some(d) = date {
        s += &format!("<dc:date>{d}</dc:date>\n");
    }
    s += "</rdf:Description>\n</rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"w\"?>";
    s
}

fn article_pdf() -> Vec<u8> {
    make_pdf(&Spec {
        pages: vec![ARTICLE_LINES.to_vec()],
        info: vec![
            ("Author", "Researcher, A.; Scholar, B."),
            ("CreationDate", "D:20240315120000Z"),
        ],
        xmp: Some(xmp(None, None, Some("Journal of Toolpath Research"), None)),
        compress: false,
        raw_flate: None,
    })
}

fn preprint_pdf() -> Vec<u8> {
    make_pdf(&Spec {
        pages: vec![PREPRINT_LINES.to_vec()],
        info: Vec::new(),
        xmp: Some(xmp(
            Some("Trochoidal Milling of Deep Pockets with a Ball-Nose Cutter"),
            Some("<rdf:li>Mika Laboratory</rdf:li><rdf:li>Sage Example</rdf:li>"),
            None,
            Some("2024-05-06"),
        )),
        compress: false,
        raw_flate: None,
    })
}

fn book_pdf() -> Vec<u8> {
    make_pdf(&Spec {
        pages: vec![BOOK_LINES.to_vec()],
        info: Vec::new(),
        xmp: Some(xmp(
            Some("Handbook of Toolpath Computation"),
            Some("<rdf:li>Pressmann, Petra</rdf:li>"),
            Some("Demo Academic Press"),
            Some("2023-11-02"),
        )),
        compress: false,
        raw_flate: None,
    })
}

#[test]
fn three_public_pdfs_import() {
    let dir = write_folder(
        "q20-three",
        &[
            ("a-article.pdf", article_pdf().as_slice()),
            ("b-preprint.pdf", preprint_pdf().as_slice()),
            ("c-book.pdf", book_pdf().as_slice()),
        ],
    );
    let got = import_pdf_folder(&dir).expect("the folder imports");
    assert!(got.skipped.is_empty(), "{:?}", got.skipped);
    assert_eq!(
        got.refs.len(),
        3,
        "one record for each PDF, in file-name order"
    );

    let a = &got.refs[0];
    assert_eq!(
        a.title,
        "Scallop height in ball-end milling of curved pockets"
    );
    assert_eq!(a.authors, ["Researcher, A.", "Scholar, B."]);
    assert_eq!(a.year, 2024);
    assert_eq!(a.kind, "article");
    assert_eq!(a.doi.as_deref(), Some("10.1234/labs.2024.001"));
    assert_eq!(
        a.url.as_deref(),
        Some("https://doi.org/10.1234/labs.2024.001")
    );
    assert_eq!(a.publisher, "Journal of Toolpath Research");
    assert_eq!(a.id, "researcher2024scallop");

    let b = &got.refs[1];
    assert_eq!(
        b.title, "Trochoidal Milling of Deep Pockets with a Ball-Nose Cutter",
        "the XMP title wins over the page text"
    );
    assert_eq!(b.authors, ["Laboratory, Mika", "Example, Sage"]);
    assert_eq!(b.year, 2024);
    assert_eq!(b.kind, "preprint");
    assert_eq!(
        b.arxiv.as_deref(),
        Some("2401.00001"),
        "the version is dropped"
    );
    assert_eq!(b.url.as_deref(), Some("https://arxiv.org/abs/2401.00001"));
    assert_eq!(
        b.publisher, "arXiv",
        "an arXiv-only record is published by arXiv"
    );
    assert_eq!(b.id, "laboratory2024trochoidal");

    let c = &got.refs[2];
    assert_eq!(c.title, "Handbook of Toolpath Computation");
    assert_eq!(c.authors, ["Pressmann, Petra"]);
    assert_eq!(c.year, 2023);
    assert_eq!(c.kind, "book");
    assert_eq!(c.isbn.as_deref(), Some("978-3-030-12345-1"));
    assert_eq!(c.publisher, "Demo Academic Press");
    assert_eq!(
        c.url, None,
        "an ISBN-only record has no landing page of its own"
    );
    assert_eq!(c.id, "pressmann2023handbook");
}

#[test]
fn a_compressed_content_stream_is_read() {
    let bytes = make_pdf(&Spec {
        pages: vec![ARTICLE_LINES.to_vec()],
        info: vec![("CreationDate", "D:20240315120000Z")],
        xmp: Some(xmp(None, None, Some("Journal of Toolpath Research"), None)),
        compress: true,
        raw_flate: None,
    });
    let r = import_pdf_bytes(&bytes).expect("the stored-deflate stream decodes");
    assert_eq!(r.doi.as_deref(), Some("10.1234/labs.2024.001"));
    assert_eq!(
        r.title,
        "Scallop height in ball-end milling of curved pockets"
    );
}

#[test]
fn a_huffman_compressed_content_stream_is_read() {
    // the first-page content of the article fixture, compressed with zlib level 9 (a dynamic
    // Huffman block); the bytes are fixed, so the test does not depend on a compressor here
    let flate: Vec<u8> = vec![
        0x78, 0xDA, 0x45, 0x8E, 0x4B, 0x0E, 0x82, 0x30, 0x00, 0x44, 0xAF, 0x32, 0x4B, 0x30, 0xA1,
        0xF4, 0x97, 0x98, 0xB8, 0x93, 0x44, 0x17, 0xC6, 0x95, 0xF4, 0x02, 0xA5, 0x14, 0x5A, 0xAD,
        0x94, 0x14, 0xF0, 0xFC, 0xC2, 0x42, 0x4C, 0x66, 0x35, 0x79, 0x2F, 0x33, 0x95, 0x42, 0x79,
        0x65, 0x60, 0x0C, 0xAA, 0x03, 0x93, 0x50, 0x77, 0x1C, 0xF9, 0x1A, 0x0A, 0xD5, 0x22, 0xBB,
        0xC5, 0x25, 0x0D, 0x3A, 0x20, 0x76, 0x50, 0x31, 0x86, 0x51, 0xCF, 0x0E, 0x0F, 0x3B, 0x59,
        0x9D, 0x8C, 0x03, 0xE3, 0xC8, 0x44, 0x0E, 0x4E, 0xB9, 0x84, 0x10, 0x85, 0x64, 0x39, 0xD4,
        0x13, 0xEA, 0x80, 0xAC, 0x8D, 0xFE, 0xC4, 0x28, 0x61, 0x5C, 0xC8, 0x32, 0xE8, 0x66, 0x22,
        0x1B, 0x43, 0x28, 0xFD, 0x13, 0xB5, 0xD1, 0x21, 0xC4, 0x11, 0xCE, 0xFA, 0xDE, 0xCD, 0xF0,
        0x03, 0x9A, 0xB5, 0x28, 0xEC, 0xD0, 0xE2, 0xED, 0x43, 0xF0, 0x43, 0xBF, 0x6D, 0x9A, 0x25,
        0x7D, 0x6C, 0x8B, 0x31, 0x9A, 0x97, 0x9D, 0xA7, 0x5D, 0x3E, 0x93, 0xFD, 0x84, 0x4D, 0xD0,
        0xAB, 0x53, 0x11, 0xD4, 0xC6, 0xC5, 0xA0, 0xD3, 0x0F, 0xBA, 0xA8, 0x2F, 0xB6, 0x3C, 0x3F,
        0x2B,
    ];
    let bytes = make_pdf(&Spec {
        pages: vec![ARTICLE_LINES.to_vec()],
        info: vec![("CreationDate", "D:20240315120000Z")],
        xmp: Some(xmp(None, None, Some("Journal of Toolpath Research"), None)),
        compress: false,
        raw_flate: Some(flate),
    });
    let r = import_pdf_bytes(&bytes).expect("the Huffman stream decodes");
    assert_eq!(r.doi.as_deref(), Some("10.1234/labs.2024.001"));
    assert_eq!(
        r.title,
        "Scallop height in ball-end milling of curved pockets"
    );
}

#[test]
fn a_pdf_without_an_identifier_is_skipped() {
    let bytes = make_pdf(&Spec {
        pages: vec![vec!["A study of nothing in particular at all"]],
        info: vec![("CreationDate", "D:20240315120000Z")],
        xmp: Some(xmp(None, None, Some("Nobody Press"), None)),
        compress: false,
        raw_flate: None,
    });
    let err = import_pdf_bytes(&bytes).expect_err("no DOI, arXiv id or ISBN");
    assert!(err.contains("no public citation"), "{err}");
}

#[test]
fn a_pdf_without_a_publisher_is_skipped() {
    let bytes = make_pdf(&Spec {
        pages: vec![vec![
            "Journal of Toolpath Research 12 (3) 2024 33-41",
            "doi:10.1234/labs.2024.002",
            "Scallop height in ball-end milling of curved pockets",
        ]],
        info: vec![("CreationDate", "D:20240315120000Z")],
        xmp: None,
        compress: false,
        raw_flate: None,
    });
    let err = import_pdf_bytes(&bytes).expect_err("no publisher in the metadata");
    assert!(err.contains("no publisher"), "{err}");
}

#[test]
fn an_isbn10_is_found() {
    let bytes = make_pdf(&Spec {
        pages: vec![vec!["Old Books and Toolpaths", "ISBN 0-306-40615-2"]],
        info: Vec::new(),
        xmp: Some(xmp(
            Some("Old Books and Toolpaths"),
            Some("<rdf:li>Pressmann, Petra</rdf:li>"),
            Some("Demo Academic Press"),
            Some("1998-01-01"),
        )),
        compress: false,
        raw_flate: None,
    });
    let r = import_pdf_bytes(&bytes).expect("the ISBN-10 imports");
    assert_eq!(r.isbn.as_deref(), Some("0-306-40615-2"));
    assert_eq!(r.kind, "book");
    assert_eq!(r.year, 1998);
}

#[test]
fn non_pdfs_are_ignored_and_broken_files_are_skipped() {
    let dir = write_folder(
        "q20-mixed",
        &[
            ("notes.txt", b"not a pdf".as_slice()),
            ("a-article.PDF", article_pdf().as_slice()),
            ("broken.pdf", b"%PDF-1.4\nthis is not a pdf\n".as_slice()),
        ],
    );
    let got = import_pdf_folder(&dir).expect("the folder imports");
    assert_eq!(
        got.refs.len(),
        1,
        "the upper-case .PDF counts, the .txt does not"
    );
    assert_eq!(got.skipped.len(), 1, "{:?}", got.skipped);
    assert!(
        got.skipped[0].starts_with("broken.pdf: not a readable PDF"),
        "{:?}",
        got.skipped
    );
}

#[test]
fn duplicate_ids_are_skipped() {
    let dir = write_folder(
        "q20-dup",
        &[
            ("one.pdf", article_pdf().as_slice()),
            ("two.pdf", article_pdf().as_slice()),
        ],
    );
    let got = import_pdf_folder(&dir).expect("the folder imports");
    assert_eq!(got.refs.len(), 1);
    assert_eq!(got.skipped.len(), 1);
    assert!(
        got.skipped[0].contains("duplicate id researcher2024scallop"),
        "{:?}",
        got.skipped
    );
}

#[test]
fn a_missing_folder_is_an_error() {
    let err = import_pdf_folder(std::path::Path::new("/nonexistent/q20-folder"))
        .expect_err("the folder cannot be read");
    assert!(err.contains("nonexistent"), "{err}");
}

/// A packet with a prism cover date and no `dc:date`; the file's own date is 2015.
fn prism_pdf() -> Vec<u8> {
    let xmp = "<?xpacket begin=\"\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n<rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:prism=\"http://prismstandard.org/namespaces/basic/3.0/\">\n<dc:title>Scallop height in ball-end milling of curved pockets</dc:title>\n<dc:publisher>Journal of Toolpath Research</dc:publisher>\n<prism:coverDate>1998-01-01</prism:coverDate>\n</rdf:Description>\n</rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"w\"?>";
    make_pdf(&Spec {
        pages: vec![vec!["doi:10.1234/labs.2024.003"]],
        info: vec![("CreationDate", "D:20150601120000Z")],
        xmp: Some(xmp.to_string()),
        compress: false,
        raw_flate: None,
    })
}

#[test]
fn a_publication_date_wins_over_the_file_date() {
    // The prism cover date is the publication year; the file's 2015 date is not (review S2).
    let (r, note) = import_pdf_bytes_noted(&prism_pdf()).expect("the cover date imports");
    assert_eq!(r.year, 1998);
    assert_eq!(note, None);
}

#[test]
fn a_year_from_the_file_date_is_marked() {
    // The article fixture has no publication date, only a CreationDate (review S2).
    let (r, note) = import_pdf_bytes_noted(&article_pdf()).expect("the fixture imports");
    assert_eq!(r.year, 2024);
    let note = note.expect("the year comes only from CreationDate");
    assert!(note.contains("file's own date"), "{note}");
}

#[test]
fn the_folder_names_the_file_of_a_file_date_year() {
    let dir = write_folder(
        "q20-year-note",
        &[("a-article.pdf", article_pdf().as_slice())],
    );
    let got = import_pdf_folder(&dir).expect("the folder imports");
    assert_eq!(got.refs.len(), 1);
    assert!(got.skipped.is_empty(), "{:?}", got.skipped);
    assert_eq!(got.notes.len(), 1, "{:?}", got.notes);
    assert!(
        got.notes[0].starts_with("a-article.pdf: year 2024"),
        "{:?}",
        got.notes
    );
}

#[test]
fn an_unterminated_entity_keeps_the_text_as_written() {
    // A `&` the packet did not close with `;` is written back without adding one (review N4).
    let bytes = make_pdf(&Spec {
        pages: vec![vec!["doi:10.1234/labs.2024.009"]],
        info: Vec::new(),
        xmp: Some(xmp(
            Some("R & D &end"),
            None,
            Some("Demo Academic Press"),
            Some("2024-05-06"),
        )),
        compress: false,
        raw_flate: None,
    });
    let r = import_pdf_bytes(&bytes).expect("the packet imports");
    assert_eq!(r.title, "R & D &end");
}
