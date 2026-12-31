mod atom;
mod big_operator;
mod delimiter;
mod fraction;
mod scripts;

#[cfg(test)]
mod tests;

use std::cmp::max;

use matatree::{editor::cursor::Cursor, layout::*, tree::*};

use crate::layout::{
    atom::layout_atom,
    scripts::{sub_script, super_script},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RatatuiLayout;

type RatatuiMeasurementResult = matatree::layout::MeasurementResult<RatatuiLayout>;

impl FontLayout<i16> for RatatuiLayout {
    fn measure_char(&self, _: char) -> Measurement<i16> {
        Measurement {
            width: 1,
            ascent: 1,
            descent: 0,
        }
    }
}

const EMPTY_SEQUENCE_CHAR: char = '░';

impl LayoutEngine for RatatuiLayout {
    type Unit = i16;

    type FontLayout = Self;

    fn layout_sequence(
        sequence: SequenceRef<'_>,
        highlighted: bool,
        cursor: Option<&Cursor>,
    ) -> RatatuiMeasurementResult {
        let (this_sequence_highlighted, highlighted_range) = cursor
            .filter(|c| c.sequence_id() == sequence.id())
            .map_or_default(|c| (true, c.highlight_range(&sequence)));

        let mut check_cursor = !this_sequence_highlighted;

        let mut measurement = Measurement {
            width: 0,
            ascent: 1,
            descent: 0,
        };

        let mut results = Vec::new();

        let mut last_measurement = None;

        for (index, child) in sequence.children().into_iter().enumerate() {
            let child_highlighted = highlighted_range
                .as_ref()
                .is_some_and(|range| range.contains(&index));
            let child_highlighted = highlighted || child_highlighted;

            match child {
                ChildRef::Atom(atom) => {
                    let layout = layout_atom(atom);
                    last_measurement = Some(layout.measurement);
                    results.push((child_highlighted, layout));
                }
                ChildRef::Container(container_ref) => {
                    let res = match container_ref.kind() {
                        ContainerKind::SubScript { sequence }
                            if let Some(prev_measurement) = last_measurement =>
                        {
                            let previous_descent = prev_measurement.descent;

                            sub_script(
                                container_ref.tree().get_sequence(*sequence).unwrap(),
                                cursor,
                                child_highlighted,
                                previous_descent,
                            )
                        }
                        ContainerKind::SuperScript { sequence }
                            if let Some(prev_measurement) = last_measurement =>
                        {
                            let previous_ascent = prev_measurement.ascent;

                            super_script(
                                container_ref.tree().get_sequence(*sequence).unwrap(),
                                cursor,
                                child_highlighted,
                                previous_ascent,
                            )
                        }
                        _ => {
                            let layout = Self::layout_container(
                                container_ref,
                                child_highlighted,
                                check_cursor.then_some(cursor).flatten(),
                            );

                            last_measurement = Some(layout.measurement);

                            layout
                        }
                    };

                    check_cursor ^= res.cursor_pos.is_some();

                    measurement.ascent = max(res.measurement.ascent, measurement.ascent);
                    measurement.descent = max(res.measurement.descent, measurement.descent);

                    results.push((child_highlighted, res));
                }
            }
        }

        let mut cursor_child = this_sequence_highlighted
            .then(|| cursor.map(Cursor::child_index))
            .flatten();

        let mut cursor_pos = if cursor_child.take_if(|i| *i == 0).is_some() {
            Some((
                Position {
                    x: 0,
                    y: measurement.ascent - 1,
                },
                1,
            ))
        } else {
            None
        };

        let mut positioned_children = Vec::with_capacity(results.len());
        let mut current_x_pos: i16 = 0;

        if let Some((_, MeasurementResult { kind, .. })) = results.first() {
            if matches!(
                kind,
                NodeKindRef::Fraction { .. } | NodeKindRef::BigOperator { .. }
            ) {
                if sequence.is_root() {
                    current_x_pos += 1;
                } else if let Some((position, ..)) = &mut cursor_pos {
                    position.sub_assign_x(1);
                }
            }
        } else {
            results.push((
                false,
                MeasurementResult {
                    kind: NodeKindRef::Char {
                        ch: EMPTY_SEQUENCE_CHAR,
                    },
                    cursor_pos: None,
                    measurement: RatatuiLayout.measure_char(EMPTY_SEQUENCE_CHAR),
                },
            ));
        }

        let mut previous_was_char = false;

        for (idx, (highlighted, res)) in results.into_iter().enumerate() {
            let is_char = matches!(res.kind, NodeKindRef::Char { .. });

            if idx > 0 && !(previous_was_char && is_char) {
                current_x_pos += 1;
            }
            previous_was_char = is_char;

            if cursor_child
                .take_if(|cursor_idx| *cursor_idx == idx)
                .is_some()
            {
                cursor_pos = Some(match &res.kind {
                    NodeKindRef::Char { .. } | NodeKindRef::Operator { .. } => (
                        Position {
                            x: current_x_pos,
                            y: measurement.ascent - 1,
                        },
                        1,
                    ),
                    NodeKindRef::SingleSequence { .. }
                    | NodeKindRef::Fraction { .. }
                    | NodeKindRef::BigOperator { .. }
                    | NodeKindRef::Delimited { .. } => (
                        Position {
                            x: current_x_pos - 1,
                            y: measurement.ascent - 1,
                        },
                        1,
                    ),
                    NodeKindRef::Sequence { .. } => {
                        unreachable!("Sequence cannot be a child of a sequence")
                    }
                })
            }

            let child_y = measurement.ascent - res.measurement.ascent;

            if cursor_child.is_none() && !this_sequence_highlighted {
                cursor_pos = cursor_pos.or_else(|| {
                    res.cursor_pos.and_then(|(position, h)| {
                        Some((
                            position
                                .checked_add_x(&current_x_pos)?
                                .checked_add_y(&child_y)?,
                            h,
                        ))
                    })
                });
            }

            positioned_children.push(PositionedNodeRef {
                position: Position {
                    x: current_x_pos,
                    y: child_y,
                },
                kind: res.kind,
                measurement: res.measurement,
                highlighted,
            });

            current_x_pos += res.measurement.width;
        }

        if cursor_child == Some(positioned_children.len()) {
            cursor_pos = Some((
                Position {
                    x: current_x_pos,
                    y: measurement.ascent - 1,
                },
                1,
            ));
        }

        measurement.width = max(current_x_pos, 1);

        MeasurementResult {
            kind: NodeKindRef::Sequence {
                sequence: positioned_children,
            },
            measurement,
            cursor_pos,
        }
    }

    fn layout_container(
        container: ContainerRef<'_>,
        highlighted: bool,
        cursor: Option<&Cursor>,
    ) -> RatatuiMeasurementResult {
        let get_sequence = |id| container.tree().get_sequence(id).unwrap();

        match *container.kind() {
            ContainerKind::Fraction {
                numerator,
                denominator,
            } => fraction::layout_fraction(
                cursor,
                highlighted,
                get_sequence(numerator),
                get_sequence(denominator),
            ),
            ContainerKind::SubScript { sequence } => {
                sub_script(get_sequence(sequence), cursor, highlighted, 0)
            }
            ContainerKind::SuperScript { sequence } => {
                super_script(get_sequence(sequence), cursor, highlighted, 0)
            }
            ContainerKind::Sum {
                upper_bound,
                variable_definition,
            } => big_operator::layout_big_op(
                highlighted,
                BigOperatorKind::Sum,
                get_sequence(variable_definition),
                get_sequence(upper_bound),
                cursor,
            ),
            ContainerKind::Product {
                upper_bound,
                variable_definition,
            } => big_operator::layout_big_op(
                highlighted,
                BigOperatorKind::Product,
                get_sequence(variable_definition),
                get_sequence(upper_bound),
                cursor,
            ),
            ContainerKind::Brackets {
                bracket_type,
                sequence,
            } => {
                let (left_delim, right_delim) = match bracket_type {
                    Brackets::PartialBracketsStart => (
                        Delimiter::Known(DelimiterKind::OpeningBracket),
                        Delimiter::Assumed(DelimiterKind::ClosingBracket),
                    ),
                    Brackets::PartialBracketsEnd => (
                        Delimiter::Assumed(DelimiterKind::OpeningBracket),
                        Delimiter::Known(DelimiterKind::ClosingBracket),
                    ),
                    Brackets::BracketsFull => (
                        Delimiter::Known(DelimiterKind::OpeningBracket),
                        Delimiter::Known(DelimiterKind::ClosingBracket),
                    ),
                };

                delimiter::layout_delimiter(
                    cursor,
                    highlighted,
                    left_delim,
                    right_delim,
                    get_sequence(sequence),
                )
            }
        }
    }
}
