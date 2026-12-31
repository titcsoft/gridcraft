//! The open font that stands in for a font a workbook names, where that font is not installed: in a
//! browser, and in any other program that shows a workbook with the fonts it brings along. One rule
//! for all of them, and the one a PDF follows ([`Font::family_for`]), so that a workbook looks the
//! same wherever it is opened.

use gridcraft_pdf::{Family, Font};

/// Liberation is as wide as Times New Roman, Arial and Courier New, and Carlito as Calibri.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandIn {
    LiberationSerif,
    LiberationSans,
    LiberationMono,
    Carlito,
}

impl StandIn {
    pub const ALL: [Self; 4] = [Self::LiberationSerif, Self::LiberationSans, Self::LiberationMono, Self::Carlito];

    /// The stand-in for the font called `name`: the one as wide where there is one, else the one of
    /// its kind. Aptos has none as wide; Carlito is the nearest that never needs a wider column.
    pub fn for_font(name: &str) -> Self {
        let lower = name.trim().to_ascii_lowercase();
        match Font::family_for(&lower) {
            Family::Serif => Self::LiberationSerif,
            Family::Mono => Self::LiberationMono,
            Family::Sans if ["calibri", "carlito", "aptos"].iter().any(|font| lower.starts_with(font)) => Self::Carlito,
            Family::Sans => Self::LiberationSans,
        }
    }

    /// The name of the font family.
    pub fn family(self) -> &'static str {
        match self {
            Self::LiberationSerif => "Liberation Serif",
            Self::LiberationSans => "Liberation Sans",
            Self::LiberationMono => "Liberation Mono",
            Self::Carlito => "Carlito",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StandIn;

    #[test]
    fn a_font_gets_the_one_as_wide_or_the_one_of_its_kind() {
        for (font, family) in [
            ("Times New Roman", "Liberation Serif"),
            ("Cambria", "Liberation Serif"),
            ("Arial", "Liberation Sans"),
            ("Tahoma", "Liberation Sans"),
            ("Verdana", "Liberation Sans"),
            ("Microsoft Sans Serif", "Liberation Sans"),
            ("A font nobody knows", "Liberation Sans"),
            ("", "Liberation Sans"),
            ("Courier New", "Liberation Mono"),
            ("CALIBRI", "Carlito"),
            (" Calibri Light", "Carlito"),
            ("Aptos Narrow", "Carlito"),
            ("Aptos Serif", "Liberation Serif"),
            ("Aptos Mono", "Liberation Mono"),
        ] {
            assert_eq!(StandIn::for_font(font).family(), family, "{font:?}");
        }
    }
}
