use matatree::editor::{CursoredTree, Editor};
use matatree_tui::RatatuiEditor;
use ratatui::{
    DefaultTerminal, Frame,
    buffer::CellWidth,
    crossterm::event::{
        self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent, MouseEventKind,
    },
    layout::{Constraint, Rect},
    style::{Style, Stylize},
    widgets::{Block, Paragraph, Shadow, Widget, Wrap},
};

use crate::app::result::{PastWidget, ResultWidget};

mod result;

pub struct App {
    history: Vec<PastWidget>,
    /// The distance of the current repl line from the top of the screen
    scroll: i16,
    current_prompt: String,
    current: RatatuiEditor,
    exit_popup: bool,
}

const PROMPT_TEXT: &str = "maths> ";

impl App {
    pub fn new() -> Self {
        Self {
            history: Vec::new(),
            scroll: 0,
            current: RatatuiEditor::from_tree(CursoredTree::default()),
            current_prompt: PROMPT_TEXT.into(),
            exit_popup: false,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
        loop {
            terminal.draw(|f| self.draw(f))?;

            let event = event::read()?;

            if self.exit_popup {
                if matches!(
                    event,
                    Event::Key(KeyEvent {
                        code: KeyCode::Enter,
                        ..
                    })
                ) {
                    break Ok(());
                } else {
                    if event.is_key_press() {
                        self.exit_popup = false;
                    }

                    continue;
                }
            }

            match event {
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::ScrollUp,
                    ..
                })
                | Event::Key(KeyEvent {
                    code: KeyCode::Up, ..
                }) => self.scroll -= 1,
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::ScrollDown,
                    ..
                })
                | Event::Key(KeyEvent {
                    code: KeyCode::Down,
                    ..
                }) => self.scroll += 1,
                Event::Key(KeyEvent {
                    code: KeyCode::Esc,
                    kind: KeyEventKind::Press,
                    ..
                }) => self.exit_popup = true,
                Event::Key(KeyEvent {
                    code: KeyCode::Enter,
                    ..
                }) => {
                    let past = PastWidget {
                        prompt: self.current_prompt.clone(),
                        editor: self.current.snapshot(),
                        result: ResultWidget {},
                    };

                    self.current.cursored_tree_mut().clear();

                    self.history.push(past);
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Right,
                    modifiers,
                    kind,
                    ..
                }) if modifiers.contains(KeyModifiers::ALT) && !kind.is_release() => {
                    self.current.move_right();
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Left,
                    modifiers,
                    kind,
                    ..
                }) if modifiers.contains(KeyModifiers::ALT) && !kind.is_release() => {
                    self.current.move_left();
                }
                event => self.current.handle_event(event),
            };
        }
    }

    pub fn draw(&self, frame: &mut Frame) {
        let area = frame.area();
        let buf = frame.buffer_mut();

        let current_area = Rect {
            y: self.scroll.try_into().unwrap_or_default(),
            height: area.height.saturating_sub(self.scroll.unsigned_abs()),
            ..area
        };

        if !current_area.is_empty() {
            let prompt_width = self.current_prompt.cell_width();

            buf.set_string(
                current_area.x,
                current_area.y,
                &self.current_prompt,
                Style::default(),
            );

            let tree_area = Rect {
                x: current_area.x.saturating_add(prompt_width),
                width: current_area.width.saturating_sub(prompt_width),
                ..current_area
            };

            <&RatatuiEditor as Widget>::render(&self.current, tree_area, buf);
        }

        if self.exit_popup {
            const EXIT_MESSAGE: &str = "Press Enter to confirm exit";

            let popup_area = area.centered(Constraint::Max(20), Constraint::Max(5));

            Paragraph::new(EXIT_MESSAGE)
                .block(
                    Block::bordered()
                        .shadow(Shadow::medium_shade().red())
                        .light_red()
                        .title("Exit?"),
                )
                .wrap(Wrap::default())
                .centered()
                .render(popup_area, buf);
        }
    }
}
