use matatree::{
    layout::{
        Delimiter, DelimiterKind, LayoutEngine, MeasurementResult, NodeKindRef, PositionedNodeRef,
    },
    render::RenderContext,
};
use ratatui::{
    buffer::Buffer,
    layout::{Offset, Rect, Size},
    style::Style,
};

use crate::render::constants::*;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RatatuiRender;

#[rustfmt::skip]
pub(crate) mod constants {
    use ratatui::style::{Color, Style};

    // Vertical Line
    pub(super) const VERTICAL_LINE_EXTENSION: char = '⎪';

    // Parenthesis
    pub(super) const PAREN_LEFT: char  = '(';
    pub(super) const PAREN_RIGHT: char = ')';

    pub(super) const UPPER_PAREN_LEFT: char   = '⎛';
    pub(super) const MIDDLE_PAREN_LEFT: char  = '⎜';
    pub(super) const LOWER_PAREN_LEFT: char   = '⎝';

    pub(super) const UPPER_PAREN_RIGHT: char  = '⎞';
    pub(super) const MIDDLE_PAREN_RIGHT: char = '⎟';
    pub(super) const LOWER_PAREN_RIGHT: char  = '⎠';

    // Square brackets
    pub(super) const SQUARE_BRACKET_LEFT: char  = '[';
    pub(super) const SQUARE_BRACKET_RIGHT: char = ']';

    pub(super) const UPPER_SQUARE_BRACKET_LEFT: char   = '⎡';
    pub(super) const MIDDLE_SQUARE_BRACKET_LEFT: char  = '⎢';
    pub(super) const LOWER_SQUARE_BRACKET_LEFT: char   = '⎣';

    pub(super) const UPPER_SQUARE_BRACKET_RIGHT: char  = '⎤';
    pub(super) const MIDDLE_SQUARE_BRACKET_RIGHT: char = '⎥';
    pub(super) const LOWER_SQUARE_BRACKET_RIGHT: char  = '⎦';

    // Curly brackets
    pub(super) const CURLY_LEFT: char  = '{';
    pub(super) const CURLY_RIGHT: char = '}';

    pub (super) const CURLY_BRACKET_UPPER_LEFT_LOWER_RIGHT: char = '⎰';
    pub (super) const CURLY_BRACKET_UPPER_RIGHT_LOWER_LEFT: char = '⎱';

    pub(super) const CURLY_EXTENSION: char    = '⎪';

    pub(super) const UPPER_CURLY_LEFT: char   = '⎧';
    pub(super) const MIDDLE_CURLY_LEFT: char  = '⎨';
    pub(super) const LOWER_CURLY_LEFT: char   = '⎩';

    pub(super) const UPPER_CURLY_RIGHT: char  = '⎫';
    pub(super) const MIDDLE_CURLY_RIGHT: char = '⎬';
    pub(super) const LOWER_CURLY_RIGHT: char  = '⎭';

    type BigOperatorChars = [[char; 3]; 3];

    pub(super) const SUM: BigOperatorChars = [
        ['┏','━','━'],
        ['━','┫',' '],
        ['┗','━','━']
    ];
    pub(super) const PRODUCT: BigOperatorChars = [
        ['┏','━','┓'],
        ['┃',' ','┃'],
        ['┃',' ','┃']
    ];

    pub(crate) const TEXT_HIGHLIGHT_COLOUR: Color = Color::Black;
    pub(crate) const BACKGROUND_HIGHLIGHT_COLOUR: Color = Color::White;

    pub(crate) const TEXT_COLOUR: Color = Color::White;

    pub(crate) const CURSOR_COLOUR: Color = Color::Blue;

    pub(super) const DIM_STYLE: Style = Style::new().dim().gray();
}

impl<L: LayoutEngine<Unit = i16>> matatree::render::Renderer<L> for RatatuiRender {
    type Rect = ratatui::prelude::Rect;

    type Canvas = ratatui::buffer::Buffer;

    fn render_layout(
        layout: MeasurementResult<L>,
        highlighted: bool,
        area: Self::Rect,
        buf: &mut Self::Canvas,
        // TODO add context handling
        _ctx: &RenderContext<'_>,
    ) {
        fn render_positioned_node<L: LayoutEngine<Unit = i16>>(
            node_ref: PositionedNodeRef<L>,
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

                    if highlighted {
                        cell.set_fg(TEXT_HIGHLIGHT_COLOUR)
                            .set_bg(BACKGROUND_HIGHLIGHT_COLOUR)
                    } else {
                        cell.set_fg(TEXT_COLOUR)
                    };
                }
            }
            NodeKindRef::Operator { kind } => {
                if let Some(cell) = buf.cell_mut(area.as_position()) {
                    cell.set_char(kind.to_char());

                    if highlighted {
                        cell.set_fg(TEXT_HIGHLIGHT_COLOUR)
                            .set_bg(BACKGROUND_HIGHLIGHT_COLOUR)
                    } else {
                        cell.set_fg(TEXT_COLOUR)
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

                let style = match (is_thin, highlighted) {
                    (true, true) => Style::new()
                        .fg(TEXT_HIGHLIGHT_COLOUR)
                        .bg(BACKGROUND_HIGHLIGHT_COLOUR),
                    (true, false) => Style::new().fg(TEXT_COLOUR),
                    (false, true) => Style::new()
                        .fg(BACKGROUND_HIGHLIGHT_COLOUR)
                        .bg(TEXT_HIGHLIGHT_COLOUR),
                    (false, false) => Style::new().bg(TEXT_COLOUR),
                };

                for position in rect.positions() {
                    if let Some(cell) = buf.cell_mut(position) {
                        if is_thin {
                            cell.set_char('─');
                        }

                        cell.set_style(style);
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

                            if highlighted {
                                cell.set_fg(TEXT_HIGHLIGHT_COLOUR)
                                    .set_bg(BACKGROUND_HIGHLIGHT_COLOUR)
                            } else {
                                cell.set_fg(TEXT_COLOUR)
                            };
                        }
                    }
                }
            }
            NodeKindRef::Delimited {
                opening_delimiter: (opening_delimiter, opening_pos, opening_measurement),
                closing_delimiter: (closing_delimiter, closing_pos, closing_measurement),
                contained_sequence,
            } => {
                render_positioned_node(*contained_sequence, area, buf, _ctx);

                let opening_area = measurement_and_pos_to_rect(opening_pos, opening_measurement)
                    + Offset::from(area.as_position());
                let closing_area = measurement_and_pos_to_rect(closing_pos, closing_measurement)
                    + Offset::from(area.as_position());

                render_delimiter(highlighted, opening_area, buf, opening_delimiter);
                render_delimiter(highlighted, closing_area, buf, closing_delimiter);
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

                (cell.fg, cell.bg) = (cell.bg, CURSOR_COLOUR);
            }
        }
    }
}

fn measurement_and_pos_to_rect(
    position: matatree::layout::Position<i16>,
    measurement: matatree::layout::Measurement<i16>,
) -> Rect {
    let matatree::layout::Position { x, y } = position;

    Rect {
        x: x as u16,
        y: y as u16,
        width: measurement.width as u16,
        height: measurement.height() as u16,
    }
}

fn render_delimiter(highlighted: bool, area: Rect, buf: &mut Buffer, delimiter: Delimiter) {
    if area.is_empty() {
        return;
    }

    let (mut rows, x, mid_point) = (
        area.top()..area.bottom(),
        area.x,
        (area.top() + area.bottom()) / 2,
    );

    let (is_dim, delimiter) = match delimiter {
        matatree::layout::Delimiter::Assumed(delim) => (true, delim),
        matatree::layout::Delimiter::Known(delim) => (false, delim),
    };

    let style = {
        let mut style = if is_dim { DIM_STYLE } else { Style::new() };

        if highlighted {
            style = style
                .bg(BACKGROUND_HIGHLIGHT_COLOUR)
                .fg(TEXT_HIGHLIGHT_COLOUR)
        }

        style
    };

    let [mid, extension, top, bottom, single] = match delimiter {
        DelimiterKind::OpeningBracket => [
            MIDDLE_PAREN_LEFT,
            MIDDLE_PAREN_LEFT,
            UPPER_PAREN_LEFT,
            LOWER_PAREN_LEFT,
            PAREN_LEFT,
        ],
        DelimiterKind::ClosingBracket => [
            MIDDLE_PAREN_RIGHT,
            MIDDLE_PAREN_RIGHT,
            UPPER_PAREN_RIGHT,
            LOWER_PAREN_RIGHT,
            PAREN_RIGHT,
        ],
        DelimiterKind::OpeningSquareBracket => [
            MIDDLE_SQUARE_BRACKET_LEFT,
            MIDDLE_SQUARE_BRACKET_LEFT,
            UPPER_SQUARE_BRACKET_LEFT,
            LOWER_SQUARE_BRACKET_LEFT,
            SQUARE_BRACKET_LEFT,
        ],
        DelimiterKind::ClosingSquareBracket => [
            MIDDLE_SQUARE_BRACKET_RIGHT,
            MIDDLE_SQUARE_BRACKET_RIGHT,
            UPPER_SQUARE_BRACKET_RIGHT,
            LOWER_SQUARE_BRACKET_RIGHT,
            SQUARE_BRACKET_RIGHT,
        ],
        DelimiterKind::OpeningCurlyBracket => {
            if area.height == 2 {
                [
                    ' ',
                    ' ',
                    CURLY_BRACKET_UPPER_LEFT_LOWER_RIGHT,
                    CURLY_BRACKET_UPPER_RIGHT_LOWER_LEFT,
                    ' ',
                ]
            } else {
                [
                    MIDDLE_CURLY_LEFT,
                    CURLY_EXTENSION,
                    UPPER_CURLY_LEFT,
                    LOWER_CURLY_LEFT,
                    CURLY_LEFT,
                ]
            }
        }
        DelimiterKind::ClosingCurlyBracket => {
            if area.height == 2 {
                [
                    ' ',
                    ' ',
                    CURLY_BRACKET_UPPER_RIGHT_LOWER_LEFT,
                    CURLY_BRACKET_UPPER_LEFT_LOWER_RIGHT,
                    ' ',
                ]
            } else {
                [
                    MIDDLE_CURLY_RIGHT,
                    CURLY_EXTENSION,
                    UPPER_CURLY_RIGHT,
                    LOWER_CURLY_RIGHT,
                    CURLY_RIGHT,
                ]
            }
        }
        DelimiterKind::VerticalLine => [VERTICAL_LINE_EXTENSION; 5],
    };

    if let Some(top_y) = rows.next()
        && let Some(bottom_y) = rows.next_back()
    {
        if let Some(cell) = buf.cell_mut((x, top_y)) {
            cell.set_char(top);
            cell.set_style(style);
        }
        if let Some(cell) = buf.cell_mut((x, bottom_y)) {
            cell.set_char(bottom);
            cell.set_style(style);
        }
    } else {
        if let Some(cell) = buf.cell_mut((x, area.y)) {
            cell.set_char(single);
            cell.set_style(style);
        }
        return;
    }

    for y in rows {
        let ch = if y == mid_point { mid } else { extension };

        if let Some(cell) = buf.cell_mut((x, y)) {
            cell.set_char(ch);
            cell.set_style(style);
        }
    }
}
