use crate::{
    editor::cursor::Cursor,
    layout::{LayoutEngine, MeasurementResult},
    tree::{ContainerRef, SequenceRef},
};

pub trait Renderer<L: LayoutEngine> {
    type Rect;

    // The canvas type which is passed to the renderer to draw on; e.g. &mut ratatui::Buffer
    type Canvas;

    /// This just takes high level commands, the heavy lifting should be done in [`LayoutEngine`]
    fn render_layout(
        layout: MeasurementResult<L>,
        highlighted: bool,
        area: Self::Rect,
        canvas: &mut Self::Canvas,
        ctx: &RenderContext<'_>,
    );
    #[inline]
    fn render_sequence(
        sequence: SequenceRef<'_>,
        cursor: Option<&Cursor>,
        area: Self::Rect,
        canvas: &mut Self::Canvas,
        ctx: &RenderContext<'_>,
    ) {
        Self::render_layout(
            L::layout_sequence(sequence, false, cursor),
            false,
            area,
            canvas,
            ctx,
        );
    }
    #[inline]
    fn render_container(
        container: ContainerRef<'_>,
        cursor: Option<&Cursor>,
        area: Self::Rect,
        canvas: &mut Self::Canvas,
        ctx: &RenderContext<'_>,
    ) {
        Self::render_layout(
            L::layout_container(container, false, cursor),
            false,
            area,
            canvas,
            ctx,
        );
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RenderContext<'a> {
    pub defined_functions: &'a [&'a str],
    pub defined_variables: &'a [&'a str],
}

impl RenderContext<'_> {
    pub const fn none() -> Self {
        Self {
            defined_functions: &[],
            defined_variables: &[],
        }
    }
}
