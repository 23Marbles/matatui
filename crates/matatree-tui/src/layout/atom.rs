use matatree::{layout::*, tree::Atom};

use crate::layout::RatatuiMeasurementResult;

use super::RatatuiLayout;

pub fn layout_atom<'a>(atom: &'a Atom) -> RatatuiMeasurementResult {
    match *atom {
        Atom::Char(ch) => MeasurementResult {
            kind: NodeKindRef::Char { ch },
            measurement: RatatuiLayout.measure_char(ch),
            cursor_pos: None,
        },
        Atom::Operator(kind) => MeasurementResult {
            kind: NodeKindRef::Operator { kind },
            measurement: Measurement {
                width: 1,
                ascent: 1,
                descent: 0,
            },
            cursor_pos: None,
        },
    }
}
