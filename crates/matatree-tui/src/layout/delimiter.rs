use matatree::{
    editor::cursor::Cursor,
    layout::{Delimiter, LayoutEngine, Measurement, Position, PositionedNodeRef},
    tree::SequenceRef,
};

use crate::layout::{RatatuiLayout, RatatuiMeasurementResult};

pub fn layout_delimiter(
    cursor: Option<&Cursor>,
    highlighted: bool,
    left_delim: Delimiter,
    right_delim: Delimiter,
    sequence: SequenceRef<'_>,
) -> RatatuiMeasurementResult {
    let RatatuiMeasurementResult {
        kind: inner_kind,
        cursor_pos,
        measurement: inner_measurement,
    } = RatatuiLayout::layout_sequence(sequence, highlighted, cursor);

    let positioned_node = PositionedNodeRef {
        position: Position::new(2, 0),
        highlighted,
        kind: inner_kind,
        measurement: inner_measurement,
    };

    let measurement = Measurement {
        width: inner_measurement.width + 4,
        ..inner_measurement
    };

    RatatuiMeasurementResult {
        kind: matatree::layout::NodeKindRef::Delimited {
            opening_delimiter: (
                left_delim,
                Position::ZERO,
                Measurement {
                    width: 1,
                    ..measurement
                },
            ),
            closing_delimiter: (
                right_delim,
                Position::new(measurement.width - 1, 0),
                Measurement {
                    width: 1,
                    ..measurement
                },
            ),
            contained_sequence: Box::new(positioned_node),
        },
        cursor_pos: cursor_pos.map(|(pos, h)| (pos.add_x(2), h)),
        measurement,
    }
}
