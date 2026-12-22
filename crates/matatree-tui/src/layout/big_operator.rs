use std::cmp::max;

use matatree::{
    editor::cursor::Cursor,
    layout::{
        BigOperatorKind, LayoutEngine, Measurement, NodeKindRef, Position, PositionedNodeRef,
    },
    tree::SequenceRef,
};

use crate::layout::{RatatuiLayout, RatatuiMeasurementResult};

pub fn layout_big_op(
    highlighted: bool,
    big_operator_kind: BigOperatorKind,
    variable_definition: SequenceRef<'_>,
    upper_bound: SequenceRef<'_>,
    cursor: Option<&Cursor>,
) -> RatatuiMeasurementResult {
    let upper_bound_measurement_res =
        RatatuiLayout::layout_sequence(upper_bound, highlighted, cursor);
    let variable_def_measurement_res =
        RatatuiLayout::layout_sequence(variable_definition, highlighted, cursor);

    let upper_bound_measurement = upper_bound_measurement_res.measurement;
    let variable_def_measurement = variable_def_measurement_res.measurement;

    let upper_bound_pos = Position::new(4, 0);
    let variable_def_pos = Position::new(4, upper_bound_measurement.height() + 1);

    let upper_bound_positioned_node_ref = PositionedNodeRef {
        position: upper_bound_pos,
        highlighted,
        kind: upper_bound_measurement_res.kind,
        measurement: upper_bound_measurement,
    };

    let variable_def_positioned_node_ref = PositionedNodeRef {
        position: variable_def_pos,
        highlighted,
        kind: variable_def_measurement_res.kind,
        measurement: variable_def_measurement,
    };

    let measurement = Measurement {
        width: max(
            upper_bound_measurement.width,
            variable_def_measurement.width,
        ) + 4,
        ascent: max(upper_bound_measurement.height() + 1, 2),
        descent: max(variable_def_measurement.height(), 1),
    };

    let kind = NodeKindRef::BigOperator {
        kind: big_operator_kind,
        big_operator_pos: (
            Position::new(0, measurement.ascent - 2),
            Measurement {
                width: 3,
                ascent: 2,
                descent: 1,
            },
        ),
        upper_bound: Box::new(upper_bound_positioned_node_ref),
        variable_definition: Box::new(variable_def_positioned_node_ref),
    };

    let cursor_pos = match (
        upper_bound_measurement_res.cursor_pos,
        variable_def_measurement_res.cursor_pos,
    ) {
        (None, None) => None,
        (Some((pos, height)), None) => Some((pos.add_x(4), height)),
        (None, Some((pos, height))) => Some((pos.add_y(variable_def_pos.y).add_x(4), height)),
        (Some(_), Some(_)) => unreachable!("The cursor can only be in one sequence"),
    };

    RatatuiMeasurementResult {
        kind,
        cursor_pos,
        measurement,
    }
}
