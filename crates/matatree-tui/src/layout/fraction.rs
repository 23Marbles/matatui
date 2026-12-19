use std::cmp::max;

use matatree::{editor::cursor::Cursor, tree::ContainerRef};

use matatree::{layout::MeasurementResult, tree::SequenceId};

use super::*;

pub fn layout_fraction(
    container: ContainerRef<'_>,
    cursor: Option<&Cursor>,
    highlighted: bool,
    numerator: SequenceId,
    denominator: SequenceId,
) -> RatatuiMeasurementResult {
    let MeasurementResult {
        kind: numerator_kind,
        measurement: numerator_measurement,
        cursor_pos: cursor_pos1,
    } = RatatuiLayout::layout_sequence(
        container.tree().get_sequence(numerator).unwrap(),
        highlighted,
        cursor,
    );

    let MeasurementResult {
        kind: denominator_kind,
        measurement: denominator_measurement,
        cursor_pos: cursor_pos2,
    } = RatatuiLayout::layout_sequence(
        container.tree().get_sequence(denominator).unwrap(),
        highlighted,
        if cursor_pos1.is_none() { cursor } else { None },
    );

    let measurement = Measurement {
        width: max(numerator_measurement.width, denominator_measurement.width).saturating_add(2),
        ascent: numerator_measurement.height().saturating_add(1),
        descent: denominator_measurement.height(),
    };

    let numerator_node: PositionedNodeRef<RatatuiLayout> = {
        PositionedNodeRef {
            position: Position {
                // The width is 2 greater than this or bigger so this never panics in release
                x: (measurement.width - numerator_measurement.width) / 2,
                y: 0,
            },
            kind: numerator_kind,
            measurement: numerator_measurement,
            highlighted,
        }
    };

    let denom_position = Position {
        // The width is 2 greater than this or bigger so this never panics in release
        x: (measurement.width - denominator_measurement.width) / 2,
        // The denominator_measurement's height is part of measurement so it must be less
        y: measurement.height() - denominator_measurement.height(),
    };

    let denominator_node: PositionedNodeRef<RatatuiLayout> = {
        PositionedNodeRef {
            position: denom_position,
            kind: denominator_kind,
            measurement: denominator_measurement,
            highlighted,
        }
    };

    let fraction_divider_measurement = Measurement {
        ascent: 1,
        descent: 0,
        ..measurement
    };

    let fraction_diver_position = Position {
        x: 0,
        ..denom_position.sub_y(1)
    };

    let cursor_pos = (|| match (cursor_pos1, cursor_pos2) {
        (None, None) => None,
        (Some((Position { x, y }, h)), None) => Some((
            Position {
                x: x.checked_add(numerator_node.position.x)?,
                y: y.checked_add(numerator_node.position.y)?,
            },
            h,
        )),
        (None, Some((Position { x, y }, h))) => Some((
            Position {
                x: x.checked_add(denominator_node.position.x)?,
                y: y.checked_add(denominator_node.position.y)?,
            },
            h,
        )),
        (Some(_), Some(_)) => {
            log::error!(
                "Both sequences in a fraction reported having a cursor position, one is lying so no cursor passed up"
            );
            None
        }
    })();

    MeasurementResult {
        measurement,
        kind: NodeKindRef::Fraction {
            numerator: Box::new(numerator_node),
            denominator: Box::new(denominator_node),
            middle_separator: (fraction_diver_position, fraction_divider_measurement),
        },
        cursor_pos,
    }
}
