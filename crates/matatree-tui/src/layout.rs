mod atom;
mod fraction;
mod scripts;

#[cfg(test)]
mod tests;

use std::cmp::max;

use matatree::{
    editor::cursor::{ChildIdx, Cursor, TextIdx},
    layout::*,
    tree::*,
};

use crate::layout::{
    atom::layout_atom,
    scripts::{sub_script, super_script},
};

pub struct RatatuiLayout;

type RatatuiMeasurementResult<'a> = matatree::layout::MeasurementResult<'a, RatatuiLayout>;

impl FontLayout<i16> for RatatuiLayout {
    fn measure_str(&self, s: &str) -> Measurement<i16> {
        Measurement {
            width: <str as unicode_segmentation::UnicodeSegmentation>::graphemes(s, true).count()
                as i16,
            ascent: 1,
            descent: 0,
        }
    }
}

impl LayoutEngine for RatatuiLayout {
    type Unit = i16;

    type FontLayout = Self;

    fn layout_sequence<'a>(
        sequence: SequenceRef<'a>,
        cursor: Option<&Cursor>,
    ) -> RatatuiMeasurementResult<'a> {
        let this_sequence_highlighted = cursor.is_some_and(|c| c.sequence_id() == sequence.id());

        let mut check_cursor = !this_sequence_highlighted;

        let mut measurement = Measurement {
            width: 0,
            ascent: 1,
            descent: 0,
        };

        let mut results = Vec::new();

        for child in sequence.children().into_iter() {
            match child {
                ChildRef::Atom(atom) => results.push(layout_atom(atom)),
                ChildRef::Container(container_ref) => {
                    let res = match container_ref.kind() {
                        ContainerKind::SubScript { sequence }
                            if let Some(prev) = results.last() =>
                        {
                            let previous_descent = prev.measurement.descent;

                            sub_script(
                                container_ref.tree().get_sequence(*sequence).unwrap(),
                                cursor,
                                previous_descent,
                            )
                        }
                        ContainerKind::SuperScript { sequence }
                            if let Some(prev) = results.last() =>
                        {
                            let previous_ascent = prev.measurement.ascent;

                            super_script(
                                container_ref.tree().get_sequence(*sequence).unwrap(),
                                cursor,
                                previous_ascent,
                            )
                        }
                        _ => Self::layout_container(
                            container_ref,
                            check_cursor.then_some(cursor).flatten(),
                        ),
                    };

                    check_cursor ^= res.cursor_pos.is_some();

                    measurement.ascent = max(res.measurement.ascent, measurement.ascent);
                    measurement.descent = max(res.measurement.descent, measurement.descent);

                    results.push(res);
                }
            }
        }

        let cursor_child = this_sequence_highlighted
            .then(|| cursor.map(Cursor::child_index))
            .flatten();

        let mut cursor_pos =
            if this_sequence_highlighted && matches!(cursor_child, None | Some(ChildIdx::Start)) {
                Some((0, measurement.ascent - 1, 1))
            } else {
                None
            };

        let mut positioned_children = Vec::with_capacity(results.len());
        let mut current_x_pos: i16 = 0;

        if results
            .first()
            .is_some_and(|MeasurementResult { kind, .. }| {
                matches!(kind, NodeKindRef::Fraction { .. })
            })
        {
            if sequence.is_root() {
                current_x_pos += 1;
            } else if let Some((x, ..)) = &mut cursor_pos {
                *x = -1
            }
        }

        for (idx, res) in results.into_iter().enumerate() {
            if idx > 0 {
                current_x_pos += 1;
            }

            let child_y = measurement.ascent - res.measurement.ascent;

            if let Some(ChildIdx::Item {
                child_idx: cursor_idx,
                text_idx,
            }) = cursor_child
            {
                if cursor_idx == idx {
                    let (x_text_offset, y_text_offset, height) = match (&res.kind, text_idx) {
                        (NodeKindRef::Text(_), TextIdx::Idx(text_idx)) => {
                            (text_idx as i16, None, 1)
                        }
                        (NodeKindRef::Text(_), TextIdx::None) => (0, None, 1),
                        (NodeKindRef::Operator(_), _) => (
                            if let Some(
                                ChildRef::Container(_) | ChildRef::Atom(Atom::Operator(_)),
                            ) = cursor_idx
                                .checked_add(1)
                                .and_then(|idx| sequence.get_child(idx))
                            {
                                0
                            } else {
                                1
                            },
                            None,
                            1,
                        ),
                        (NodeKindRef::SingleSequence(_), _) => {
                            (res.measurement.width.saturating_sub(1), None, 1)
                        }
                        (NodeKindRef::Fraction { .. }, _) => (
                            if let Some(
                                ChildRef::Container(_) | ChildRef::Atom(Atom::Operator(_)),
                            ) = cursor_idx
                                .checked_add(1)
                                .and_then(|idx| sequence.get_child(idx))
                            {
                                res.measurement.width.saturating_sub(1)
                            } else {
                                res.measurement.width
                            },
                            Some(measurement.ascent - res.measurement.ascent),
                            res.measurement.height(),
                        ),
                        (NodeKindRef::Sequence(_), _) => {
                            unreachable!("Sequence cannot be a child of a sequence")
                        }
                    };
                    cursor_pos = current_x_pos.checked_add(x_text_offset).and_then(|x| {
                        Some((
                            x.checked_add(1)?,
                            y_text_offset.unwrap_or(measurement.ascent - 1),
                            height,
                        ))
                    });
                }
            } else if !this_sequence_highlighted {
                cursor_pos = cursor_pos.or_else(|| {
                    res.cursor_pos.and_then(|(x, y, h)| {
                        Some((x.checked_add(current_x_pos)?, y.checked_add(child_y)?, h))
                    })
                });
            }

            positioned_children.push(PositionedNodeRef {
                x: current_x_pos,
                y: child_y,
                kind: res.kind,
                measurement: res.measurement,
            });

            current_x_pos += res.measurement.width;
        }

        measurement.width = max(current_x_pos, 1);

        MeasurementResult {
            kind: NodeKindRef::Sequence(positioned_children),
            measurement,
            cursor_pos,
        }
    }

    fn layout_container<'a>(
        container: ContainerRef<'a>,
        cursor: Option<&Cursor>,
    ) -> RatatuiMeasurementResult<'a> {
        match *container.kind() {
            ContainerKind::Fraction {
                numerator,
                denominator,
            } => fraction::layout_fraction(container, cursor, numerator, denominator),
            ContainerKind::SubScript { sequence } => {
                sub_script(container.tree().get_sequence(sequence).unwrap(), cursor, 0)
            }
            ContainerKind::SuperScript { sequence } => {
                super_script(container.tree().get_sequence(sequence).unwrap(), cursor, 0)
            }
        }
    }
}
