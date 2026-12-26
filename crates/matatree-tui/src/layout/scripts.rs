use std::cmp::max;

use matatree::{
    editor::cursor::Cursor,
    layout::{
        LayoutEngine, Measurement, MeasurementResult, NodeKindRef, Position, PositionedNodeRef,
    },
    tree::SequenceRef,
};

use crate::layout::{RatatuiLayout, RatatuiMeasurementResult};

pub fn super_script(
    sequence: SequenceRef,
    cursor: Option<&Cursor>,
    highlighted: bool,
    previous_ascent: i16,
    previous_descent: i16,
) -> RatatuiMeasurementResult {
    let MeasurementResult {
        kind,
        cursor_pos,
        measurement,
    } = RatatuiLayout::layout_sequence(sequence, highlighted, cursor);

    MeasurementResult {
        kind: NodeKindRef::SingleSequence {
            child_sequence: Box::new(PositionedNodeRef {
                position: Position::ZERO,
                kind,
                measurement,
                highlighted,
            }),
        },
        // No change as the rect is moved up so the cursor just "goes with" it
        cursor_pos,
        measurement: Measurement {
            width: measurement.width,
            ascent: measurement.height() + max(1, previous_ascent),
            descent: previous_descent,
        },
    }
}

pub fn sub_script(
    sequence: SequenceRef,
    cursor: Option<&Cursor>,
    highlighted: bool,
    previous_descent: i16,
    previous_ascent: i16,
) -> RatatuiMeasurementResult {
    let MeasurementResult {
        kind,
        cursor_pos,
        measurement,
    } = RatatuiLayout::layout_sequence(sequence, highlighted, cursor);

    MeasurementResult {
        kind: NodeKindRef::SingleSequence {
            child_sequence: Box::new(PositionedNodeRef {
                position: Position::ZERO.add_y(previous_descent),
                kind,
                measurement,
                highlighted,
            }),
        },
        // Move the y pos down by the descent we are moving down by
        cursor_pos: cursor_pos.map(|(pos, h)| (pos.add_y(previous_descent), h)),
        measurement: Measurement {
            width: measurement.width,
            ascent: 0,
            descent: measurement.height() + previous_descent,
        },
    }
}
