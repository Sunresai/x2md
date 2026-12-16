//! EPUB end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn epub2_reading_order() {
    assert_golden("epub/epub2-reading-order/input.epub", FileFormat::Epub);
}

#[test]
fn epub3_reading_order() {
    assert_golden("epub/epub3-reading-order/input.epub", FileFormat::Epub);
}

#[test]
fn nonlinear_chapter() {
    assert_golden("epub/nonlinear-chapter/input.epub", FileFormat::Epub);
}

#[test]
fn repeated_chapter() {
    assert_golden("epub/repeated-chapter/input.epub", FileFormat::Epub);
}

#[test]
fn empty_chapter() {
    assert_golden("epub/empty-chapter/input.epub", FileFormat::Epub);
}

#[test]
fn nested_paths() {
    assert_golden("epub/nested-paths/input.epub", FileFormat::Epub);
}

#[test]
fn links_special_characters() {
    assert_golden("epub/links-special-characters/input.epub", FileFormat::Epub);
}

#[test]
fn tables_and_lists() {
    assert_golden("epub/tables-and-lists/input.epub", FileFormat::Epub);
}

#[test]
fn html_and_xhtml() {
    assert_golden("epub/html-and-xhtml/input.epub", FileFormat::Epub);
}

#[test]
fn combined_spine() {
    assert_golden("epub/combined-spine/input.epub", FileFormat::Epub);
}

#[test]
fn empty_chapter_keeps_its_position() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/e2e/fixtures/epub/empty-chapter/input.epub"
    );
    let chunks = x2md::iter_markdown(path, FileFormat::Epub, x2md::Ocr::default())
        .expect("open book")
        .collect::<Result<Vec<_>, _>>()
        .expect("read all chapters");
    assert_eq!(chunks.len(), 4);
    assert!(chunks[0].markdown.contains("До перерыва"));
    assert!(chunks[1].markdown.trim().is_empty());
    assert!(chunks[2].markdown.contains("После перерыва"));
    assert!(chunks[3].markdown.contains("Решение группы"));
}

#[test]
fn repeated_spine_reference_is_read_again_even_when_nonconforming() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/e2e/fixtures/epub/repeated-chapter/repeated-reference/input.epub"
    );
    let chunks = x2md::iter_markdown(path, FileFormat::Epub, x2md::Ocr::default())
        .expect("open book")
        .collect::<Result<Vec<_>, _>>()
        .expect("read all chapters");
    assert_eq!(chunks.len(), 4);
    assert!(chunks[0].markdown.contains("Голос рассказчика"));
    assert!(chunks[3].markdown.contains("Голос рассказчика"));
    assert_eq!(chunks[0].markdown.trim(), chunks[3].markdown.trim());
}

#[test]
fn nonlinear_chapter_is_included_in_declared_order() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/e2e/fixtures/epub/nonlinear-chapter/input.epub"
    );
    let chunks = x2md::iter_markdown(path, FileFormat::Epub, x2md::Ocr::default())
        .expect("open book")
        .collect::<Result<Vec<_>, _>>()
        .expect("read all chapters");
    assert_eq!(chunks.len(), 3);
    assert!(chunks[0].markdown.contains("Маршрут по саду"));
    assert!(chunks[1].markdown.contains("Приложение: состояние дорожек"));
    assert!(chunks[2].markdown.contains("После прогулки"));
}

#[test]
fn reviewed_books_have_equivalent_markdown_structure() {
    use pulldown_cmark::{Event, Options, Parser, Tag};

    fn events(markdown: &str) -> Vec<String> {
        let mut result = Vec::new();
        let mut text = String::new();
        for event in Parser::new_ext(markdown, Options::ENABLE_TABLES) {
            match event {
                Event::Text(value) => text.push_str(&value),
                other => {
                    if !text.is_empty() {
                        result.push(format!("text:{text}"));
                        text.clear();
                    }
                    match other {
                        Event::Start(Tag::Link {
                            link_type,
                            dest_url,
                            title,
                            id,
                        }) => {
                            result.push(format!("link:{link_type:?}:{dest_url}:{title}:{id}"));
                        }
                        _ => result.push(format!("{other:?}")),
                    }
                }
            }
        }
        if !text.is_empty() {
            result.push(format!("text:{text}"));
        }
        result
    }

    for name in [
        "epub2-reading-order",
        "epub3-reading-order",
        "nonlinear-chapter",
        "repeated-chapter",
        "empty-chapter",
        "nested-paths",
        "links-special-characters",
        "tables-and-lists",
        "html-and-xhtml",
        "combined-spine",
    ] {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("e2e/fixtures/epub")
            .join(name);
        let expected = std::fs::read_to_string(dir.join("expected.md")).expect("read reference");
        let converted = x2md::convert(
            dir.join("input.epub"),
            FileFormat::Epub,
            x2md::Ocr::default(),
        )
        .expect("convert book");
        assert_eq!(events(&converted.markdown), events(&expected), "{name}");
    }
}
