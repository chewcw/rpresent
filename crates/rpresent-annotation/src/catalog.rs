use rpresent_config::AnnotationTool;

use crate::command::AnnotationCommandParseError;

pub const TOOLS: [AnnotationTool; 8] = [
    AnnotationTool::Select,
    AnnotationTool::Pen,
    AnnotationTool::Line,
    AnnotationTool::Arrow,
    AnnotationTool::Rect,
    AnnotationTool::Ellipse,
    AnnotationTool::Eraser,
    AnnotationTool::Text,
];

/// An explicit catalog value or a request to cycle through the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset<T> {
    Value(T),
    Next,
    Prev,
}

pub fn cycle_index(index: usize, count: usize, forward: bool) -> usize {
    if forward {
        (index + 1) % count
    } else {
        (index + count - 1) % count
    }
}

/// An opaque RGB color value.
pub type Rgb = [u8; 3];

/// Parse an opaque `#RRGGBB` color. Hex digits are case insensitive.
pub fn parse_rgb(text: &str) -> Result<Rgb, AnnotationCommandParseError> {
    let invalid = || AnnotationCommandParseError::InvalidValue {
        value: text.to_owned(),
        expected: "#RRGGBB",
    };
    let digits = text.strip_prefix('#').ok_or_else(invalid)?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    let channel =
        |start: usize| u8::from_str_radix(&digits[start..start + 2], 16).map_err(|_| invalid());
    Ok([channel(0)?, channel(2)?, channel(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_step_increments_and_wraps_past_the_last_item() {
        assert_eq!(cycle_index(0, 3, true), 1);
        assert_eq!(cycle_index(2, 3, true), 0);
    }

    #[test]
    fn backward_step_decrements_and_wraps_before_the_first_item() {
        assert_eq!(cycle_index(1, 3, false), 0);
        assert_eq!(cycle_index(0, 3, false), 2);
    }

    #[test]
    fn a_single_item_stays_at_index_zero_in_both_directions() {
        assert_eq!(cycle_index(0, 1, true), 0);
        assert_eq!(cycle_index(0, 1, false), 0);
    }
}
