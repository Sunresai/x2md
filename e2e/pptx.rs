//! PPTX end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn object_order() {
    assert_golden("pptx/object-order/input.pptx", FileFormat::Pptx);
}

#[test]
fn nested_lists() {
    assert_golden("pptx/nested-lists/input.pptx", FileFormat::Pptx);
}

#[test]
fn tables() {
    assert_golden("pptx/tables/input.pptx", FileFormat::Pptx);
}

#[test]
fn speaker_notes() {
    assert_golden("pptx/speaker-notes/input.pptx", FileFormat::Pptx);
}

#[test]
fn hidden_slide() {
    assert_golden("pptx/hidden-slide/input.pptx", FileFormat::Pptx);
}

#[test]
fn empty_slide() {
    assert_golden("pptx/empty-slide/input.pptx", FileFormat::Pptx);
}

#[test]
fn links() {
    assert_golden("pptx/links/input.pptx", FileFormat::Pptx);
}

#[test]
fn chart_types() {
    assert_golden("pptx/chart-types/input.pptx", FileFormat::Pptx);
}

#[test]
fn categories() {
    assert_golden("pptx/categories/input.pptx", FileFormat::Pptx);
}

#[test]
fn combined() {
    assert_golden("pptx/combined/input.pptx", FileFormat::Pptx);
}

#[test]
fn empty_slide_chunk_keeps_page_number() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/e2e/fixtures/pptx/empty-slide/input.pptx"
    );
    let chunks = x2md::iter_markdown(path, FileFormat::Pptx, x2md::Ocr::default())
        .expect("open presentation")
        .collect::<Result<Vec<_>, _>>()
        .expect("read all slides");
    assert_eq!(chunks.len(), 5);
    assert_eq!(chunks[1].page.map(|page| page.get()), Some(2));
    assert!(chunks[1].markdown.trim().is_empty());
    assert_eq!(chunks[2].page.map(|page| page.get()), Some(3));
    assert!(chunks[2].markdown.contains("Перед выездом"));
}

#[test]
fn hidden_slide_and_notes_are_kept_in_order() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/e2e/fixtures/pptx/hidden-slide/input.pptx"
    );
    let chunks = x2md::iter_markdown(path, FileFormat::Pptx, x2md::Ocr::default())
        .expect("open presentation")
        .collect::<Result<Vec<_>, _>>()
        .expect("read all slides");
    assert_eq!(chunks.len(), 5);
    assert_eq!(chunks[1].page.map(|page| page.get()), Some(2));
    assert!(chunks[1].markdown.contains("BACKUP-17"));
    assert!(chunks[1].markdown.contains("Заметка скрытого слайда"));
    assert!(chunks[2].markdown.contains("Перед открытием канала"));
}

#[test]
fn category_paths_and_independent_xy_coordinates_are_preserved() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/e2e/fixtures/pptx/categories/input.pptx"
    );
    let document =
        x2md::convert(path, FileFormat::Pptx, x2md::Ocr::default()).expect("convert presentation");
    for row in [
        "|Север / Весна|12|",
        "|Север / Лето|16|",
        "|Юг / Весна|9|",
        "|Юг / Лето|14|",
        "|Север|1|3|",
        "|Север|3|6|",
        "|Север|5|8|",
        "|Юг|2|2|",
        "|Юг|4|5|",
        "|Юг|6|7|",
    ] {
        assert!(document.markdown.contains(row), "missing chart row: {row}");
    }
}
