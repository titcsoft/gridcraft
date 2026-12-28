//! A test binary of its own: [`embed_fonts`] changes every PDF the process writes after it.
use gridcraft_pdf::{Font, PdfDoc, embed_fonts, text_width};

const DIR: &str = "/usr/share/fonts/truetype/liberation";
const FACES: [&str; 12] = [
    "Sans-Regular",
    "Sans-Bold",
    "Sans-Italic",
    "Sans-BoldItalic",
    "Serif-Regular",
    "Serif-Bold",
    "Serif-Italic",
    "Serif-BoldItalic",
    "Mono-Regular",
    "Mono-Bold",
    "Mono-Italic",
    "Mono-BoldItalic",
];

fn drawn(text: &str) -> Vec<u8> {
    let mut doc = PdfDoc::new();
    doc.add_page(200.0, 100.0).text(10.0, 20.0, 10.0, Font::HelveticaBold, [0, 0, 0], text);
    doc.finish().unwrap()
}

fn holds(pdf: &[u8], needle: &str) -> bool {
    pdf.windows(needle.len()).any(|w| w == needle.as_bytes())
}

/// Stops after the first check where the Liberation fonts are not installed.
#[test]
fn vietnamese_text_is_set_in_the_embedded_faces() {
    let text = "Tổng tiền: 1.250.000 ₫";
    assert!(holds(&drawn(text), "/BaseFont /STSong-Light"), "a font for Chinese stands in without them");
    let faces: Option<Vec<&'static [u8]>> =
        FACES.iter().map(|face| Some(&*std::fs::read(format!("{DIR}/Liberation{face}.ttf")).ok()?.leak())).collect();
    let Some(faces) = faces else { return };
    let widths = |font| text_width(font, 10.0, "1,250,000");
    let standard = Font::ALL.map(widths);

    embed_fonts(faces.try_into().unwrap()).unwrap();

    let pdf = drawn(text);
    assert!(holds(&pdf, "/Subtype /Type3") && holds(&pdf, "/LZWDecode") && !holds(&pdf, "STSong"));
    let mixed = drawn("Tổng 你好");
    assert!(holds(&mixed, "/Subtype /Type3") && holds(&mixed, "STSong"), "only what the faces lack is left to the CJK font");
    for (font, width) in Font::ALL.into_iter().zip(standard) {
        assert!((widths(font) - width).abs() < 0.1, "{font:?} keeps the layout: {width} is now {}", widths(font));
    }
}
