use matatree_tui::EditorWidget;

pub struct ResultWidget {}

pub struct PastWidget {
    pub(super) prompt: String,
    pub(super) editor: EditorWidget,
    pub(super) result: ResultWidget,
}
