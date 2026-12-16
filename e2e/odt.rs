//! ODT end-to-end cases.

use crate::support::assert_golden;
use x2md::{FileFormat, Ocr, OcrMode, convert};

#[test]
fn nested_lists() {
    assert_golden("odt/nested-lists/input.odt", FileFormat::Odt);
}

#[test]
fn heading_levels() {
    assert_golden("odt/heading-levels/input.odt", FileFormat::Odt);
}

#[test]
fn repeated_table() {
    assert_golden("odt/repeated-table/input.odt", FileFormat::Odt);
}

#[test]
fn merged_cells() {
    assert_golden("odt/merged-cells/input.odt", FileFormat::Odt);
}

#[test]
fn styles() {
    assert_golden("odt/styles/input.odt", FileFormat::Odt);
}

#[test]
fn links_symbols() {
    assert_golden("odt/links-symbols/input.odt", FileFormat::Odt);
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("e2e/fixtures/odt/links-symbols/input.odt");
    let document = convert(
        input,
        FileFormat::Odt,
        Ocr {
            mode: OcrMode::Off,
            ..Ocr::default()
        },
    )
    .expect("the link scenario should convert");
    assert!(
        document
            .report
            .warnings
            .iter()
            .any(|warning| warning.code == "odt_skipped_link"),
        "the unsupported FTP destination should produce a warning"
    );
}

#[test]
fn formula() {
    assert_golden("odt/formula/input.odt", FileFormat::Odt);
}

#[test]
fn visible_fields() {
    assert_golden("odt/visible-fields/input.odt", FileFormat::Odt);
}

#[test]
fn contents() {
    assert_golden("odt/contents/input.odt", FileFormat::Odt);
}

#[test]
fn combined() {
    assert_golden("odt/combined/input.odt", FileFormat::Odt);
}
