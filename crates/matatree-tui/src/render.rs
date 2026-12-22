use matatree::{
    layout::{MeasurementResult, NodeKindRef, PositionedNodeRef},
    render::RenderContext,
};
use ratatui::{
    layout::{Offset, Rect, Size},
    style::Color,
};

use crate::{layout::RatatuiLayout, measurement_and_pos_to_rect};

#[cfg(test)]
mod tests;

pub struct RatatuiRender;

type BigOperatorChars = [[char; 3]; 3];

const SUM: BigOperatorChars = [['┏', '━', '━'], [' ', '━', '┫'], ['┗', '━', '━']];
const PRODUCT: BigOperatorChars = [['┏', '━', '┓'], ['┃', ' ', '┃'], ['┃', ' ', '┃']];

pub(crate) const TEXT_HIGHLIGHT_COLOUR: Color = Color::Black;
pub(crate) const BACKGROUND_HIGHLIGHT_COLOUR: Color = Color::White;

pub(crate) const TEXT_COLOUR: Color = Color::White;
pub(crate) const BACKGROUND_COLOUR: Color = Color::Reset;

pub(crate) const CURSOR_COLOUR: Color = Color::Blue;

impl matatree::render::Renderer<RatatuiLayout> for RatatuiRender {
    type Rect = ratatui::prelude::Rect;

    type Canvas = ratatui::buffer::Buffer;

    fn render_layout(
        layout: MeasurementResult<RatatuiLayout>,
        highlighted: bool,
        area: Self::Rect,
        buf: &mut Self::Canvas,
        // TODO add context handling
        _ctx: &RenderContext<'_>,
    ) {
        fn render_positioned_node(
            node_ref: PositionedNodeRef<RatatuiLayout>,
            area: ratatui::prelude::Rect,
            buf: &mut ratatui::prelude::Buffer,
            // TODO add context handling
            _ctx: &RenderContext<'_>,
        ) {
            let (Some(x), Some(y)) = (
                area.x.checked_add_signed(node_ref.position.x),
                area.y.checked_add_signed(node_ref.position.y),
            ) else {
                return;
            };

            let rect = Rect {
                x,
                y,
                width: node_ref.measurement.width as u16,
                height: node_ref.measurement.height() as u16,
            };

            if !buf.area.intersects(rect) {
                return;
            }

            let PositionedNodeRef {
                position: _,
                highlighted,
                kind,
                measurement,
            } = node_ref;

            RatatuiRender::render_layout(
                MeasurementResult {
                    kind,
                    measurement,
                    cursor_pos: None,
                },
                highlighted,
                rect,
                buf,
                _ctx,
            );
        }

        match layout.kind {
            NodeKindRef::Char { ch } => {
                if let Some(cell) = buf.cell_mut(area.as_position()) {
                    cell.set_char(ch);

                    (cell.fg, cell.bg) = if highlighted {
                        (TEXT_HIGHLIGHT_COLOUR, BACKGROUND_HIGHLIGHT_COLOUR)
                    } else {
                        (TEXT_COLOUR, BACKGROUND_COLOUR)
                    };
                }
            }
            NodeKindRef::Operator { kind } => {
                if let Some(cell) = buf.cell_mut(area.as_position()) {
                    cell.set_char(kind.to_char());

                    (cell.fg, cell.bg) = if highlighted {
                        (TEXT_HIGHLIGHT_COLOUR, BACKGROUND_HIGHLIGHT_COLOUR)
                    } else {
                        (TEXT_COLOUR, BACKGROUND_COLOUR)
                    };
                }
            }
            NodeKindRef::Sequence { sequence } => {
                for node_ref in sequence {
                    render_positioned_node(node_ref, area, buf, _ctx);
                }
            }
            NodeKindRef::SingleSequence { child_sequence } => {
                render_positioned_node(*child_sequence, area, buf, _ctx);
            }
            NodeKindRef::Fraction {
                numerator,
                middle_separator,
                denominator,
            } => {
                render_positioned_node(*numerator, area, buf, _ctx);
                render_positioned_node(*denominator, area, buf, _ctx);

                let (position, measurement) = middle_separator;
                let rect = measurement_and_pos_to_rect(position, measurement)
                    + Offset::from(area.as_position());

                let is_thin = rect.height == 1;

                let colour = match (is_thin, highlighted) {
                    (true, true) => (TEXT_HIGHLIGHT_COLOUR, BACKGROUND_HIGHLIGHT_COLOUR),
                    (true, false) => (TEXT_COLOUR, BACKGROUND_COLOUR),
                    (false, true) => (BACKGROUND_HIGHLIGHT_COLOUR, TEXT_HIGHLIGHT_COLOUR),
                    (false, false) => (BACKGROUND_COLOUR, TEXT_COLOUR),
                };

                for position in rect.positions() {
                    if let Some(cell) = buf.cell_mut(position) {
                        if is_thin {
                            cell.set_char('─');
                        }

                        (cell.fg, cell.bg) = colour;
                    }
                }
            }
            NodeKindRef::BigOperator {
                kind,
                big_operator_pos,
                upper_bound,
                variable_definition,
            } => {
                render_positioned_node(*upper_bound, area, buf, _ctx);
                render_positioned_node(*variable_definition, area, buf, _ctx);

                let big_op_rect =
                    measurement_and_pos_to_rect(big_operator_pos.0, big_operator_pos.1)
                        + Offset::from(area.as_position());

                assert_eq!(
                    big_op_rect.as_size(),
                    Size::new(3, 3),
                    "This needs to be true for the sizing of the big operators (hardcoded at [[;3];3]) to work"
                );

                let kind_chars = match kind {
                    matatree::layout::BigOperatorKind::Product => PRODUCT,
                    matatree::layout::BigOperatorKind::Sum => SUM,
                };

                for (y, row) in big_op_rect.rows().enumerate() {
                    for (x, position) in row.positions().enumerate() {
                        if let Some(cell) = buf.cell_mut(position) {
                            cell.set_char(kind_chars[y][x]);

                            (cell.fg, cell.bg) = if highlighted {
                                (TEXT_HIGHLIGHT_COLOUR, BACKGROUND_HIGHLIGHT_COLOUR)
                            } else {
                                (TEXT_COLOUR, BACKGROUND_COLOUR)
                            };
                        }
                    }
                }
            }
        }

        if let Some((matatree::layout::Position { x, y }, height)) = layout.cursor_pos {
            for y_offset in 0..height {
                let Some(cell) = area.x.checked_add_signed(x).and_then(|x| {
                    area.y
                        .checked_add_signed(y)?
                        .checked_add_signed(y_offset)
                        .and_then(|y| buf.cell_mut((x, y)))
                }) else {
                    continue;
                };

                (cell.fg, cell.bg) = (BACKGROUND_COLOUR, CURSOR_COLOUR);
            }
        }
    }
}
