use crate::{
    editor::cursor::Cursor,
    tree::{Atom, Child, SequenceMut, SequenceRef},
};

pub enum CursorContext<'a> {
    Cursor {
        before_cursor: &'a [Child],
        after_cursor: &'a [Child],
    },
    Highlighted {
        before_highlight: &'a [Child],
        highlighted: &'a [Child],
        after_highlight: &'a [Child],
    },
}

impl CursorContext<'_> {
    pub fn left_cursor(&self) -> usize {
        match *self {
            CursorContext::Cursor { before_cursor, .. }
            | CursorContext::Highlighted {
                before_highlight: before_cursor,
                ..
            } => before_cursor.len(),
        }
    }

    pub fn right_cursor(&self) -> usize {
        match *self {
            CursorContext::Cursor { before_cursor, .. } => before_cursor.len(),
            CursorContext::Highlighted {
                before_highlight,
                highlighted,
                ..
            } => before_highlight.len() + highlighted.len(),
        }
    }

    pub fn to_context_ranges(&self) -> CursorContextRanges {
        match *self {
            CursorContext::Cursor { before_cursor, .. } => CursorContextRanges::Cursor {
                child_idx: before_cursor.len(),
            },
            CursorContext::Highlighted {
                before_highlight,
                highlighted,
                ..
            } => {
                let left_cursor = before_highlight.len();

                CursorContextRanges::Highlighted {
                    highlight_start: left_cursor,
                    highlight_end: left_cursor + highlighted.len(),
                }
            }
        }
    }

    #[inline]
    pub fn before_cursor_matches_text(&self, text: &str) -> bool {
        self.before_cursor_matches_chars(text.chars())
    }

    #[inline]
    pub fn after_cursor_matches_text(&self, text: &str) -> bool {
        self.after_cursor_matches_chars(text.chars())
    }

    pub fn before_cursor_matches_chars(
        &self,
        chars: impl Iterator<Item = char> + DoubleEndedIterator,
    ) -> bool {
        let mut chars = chars.rev().peekable();

        let mut before_cursor = match *self {
            CursorContext::Cursor { before_cursor, .. }
            | CursorContext::Highlighted {
                before_highlight: before_cursor,
                ..
            } => before_cursor,
        };

        while let Some(Child::Atom(Atom::Char(ch_a))) = before_cursor.split_off_last()
            && let Some(ch_b) = chars.next()
        {
            if *ch_a != ch_b {
                return false;
            }

            if chars.peek().is_none() {
                return true;
            }
        }

        chars.peek().is_none()
    }

    pub fn after_cursor_matches_chars(&self, chars: impl Iterator<Item = char>) -> bool {
        let mut chars = chars.peekable();

        let mut after_cursor = match *self {
            CursorContext::Cursor { after_cursor, .. }
            | CursorContext::Highlighted {
                after_highlight: after_cursor,
                ..
            } => after_cursor,
        };

        while let Some(Child::Atom(Atom::Char(ch_a))) = after_cursor.split_off_first()
            && let Some(ch_b) = chars.next()
        {
            if *ch_a != ch_b {
                return false;
            }

            if chars.peek().is_none() {
                return true;
            }
        }

        chars.peek().is_none()
    }

    pub fn child_before_cursor(&self) -> Option<&Child> {
        match *self {
            CursorContext::Cursor { before_cursor, .. }
            | CursorContext::Highlighted {
                before_highlight: before_cursor,
                ..
            } => before_cursor.last(),
        }
    }
}

impl SequenceRef<'_> {
    #[inline]
    pub fn cursor_context<'a>(&'a self, cursor: &Cursor) -> CursorContext<'a> {
        let ranges = self.cursor_context_ranges(cursor);
        ranges.get_cursor_context(&self.children)
    }

    pub fn cursor_context_ranges(&self, cursor: &Cursor) -> CursorContextRanges {
        if let Some(highlight_range) = cursor.highlight_range(self) {
            CursorContextRanges::Highlighted {
                highlight_start: highlight_range.start,
                highlight_end: highlight_range.end,
            }
        } else {
            CursorContextRanges::Cursor {
                child_idx: cursor.child_index(),
            }
        }
    }
}

impl SequenceMut<'_> {
    #[inline]
    pub fn cursor_context<'a>(&'a self, cursor: &Cursor) -> CursorContext<'a> {
        let ranges = self.cursor_context_ranges(cursor);
        ranges.get_cursor_context(&self.children)
    }

    pub fn cursor_context_ranges(&self, cursor: &Cursor) -> CursorContextRanges {
        if let Some(highlight_range) = cursor.highlight_range(&self.as_ref()) {
            CursorContextRanges::Highlighted {
                highlight_start: highlight_range.start,
                highlight_end: highlight_range.end,
            }
        } else {
            CursorContextRanges::Cursor {
                child_idx: cursor.child_index(),
            }
        }
    }
}

pub enum CursorContextRanges {
    Cursor {
        child_idx: usize,
    },
    Highlighted {
        highlight_start: usize,
        highlight_end: usize,
    },
}

impl CursorContextRanges {
    fn get_cursor_context<'a>(&self, slice: &'a [Child]) -> CursorContext<'a> {
        match *self {
            CursorContextRanges::Cursor { child_idx } => CursorContext::Cursor {
                before_cursor: &slice[..child_idx],
                after_cursor: &slice[child_idx..],
            },
            CursorContextRanges::Highlighted {
                highlight_start,
                highlight_end,
            } => CursorContext::Highlighted {
                before_highlight: &slice[..highlight_start],
                highlighted: &slice[highlight_start..highlight_end],
                after_highlight: &slice[highlight_end..],
            },
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    macro_rules! make_char_children {
        () => {
            &[] as &[Child]
        };
        ($($ch:literal)+) => {
            &[ $(Child::Atom(Atom::Char($ch))),+ ]
        };
    }

    macro_rules! make_cursor_char_context {
        ([$($ch_before:literal)*], [$($ch_after:literal)*]) => {
            CursorContext::Cursor {
                before_cursor: make_char_children!($($ch_before)*),
                after_cursor: make_char_children!($($ch_after)*),
            }
        };
        ([$($ch_before:literal)*], highlight = [$($ch_highlight:literal)*], [$($ch_after:literal)*]) => {
            CursorContext::Highlighted {
                before_highlight: make_char_children!($($ch_before)*),
                highlighted: make_char_children!($($ch_highlight)*),
                after_highlight: make_char_children!($($ch_after)*),
            }
        };
    }

    #[test]
    fn after_chars_not_matches_text() {
        let context = make_cursor_char_context!(['h' 'e'], ['l' 'l' 'o']);
        assert!(!context.after_cursor_matches_text("he"))
    }

    #[test]
    fn after_one_char_mismatch_does_not_match() {
        let context = make_cursor_char_context!([], ['l' 'l' 'o']);
        assert!(!context.after_cursor_matches_text("x"))
    }

    #[test]
    fn before_chars_not_matches_text() {
        let context = make_cursor_char_context!(['h' 'e'], ['l' 'l' 'o']);
        assert!(!context.before_cursor_matches_text("llo"))
    }

    #[test]
    fn before_one_char_mismatch_does_not_match() {
        let context = make_cursor_char_context!(['h' 'e'], []);
        assert!(!context.before_cursor_matches_text("h"))
    }

    #[test]
    fn before_chars_matches_text() {
        let context = make_cursor_char_context!(['h' 'e'], ['l' 'l' 'o']);
        assert!(context.before_cursor_matches_text("he"))
    }

    #[test]
    fn after_chars_matches_text() {
        let context = make_cursor_char_context!(['h' 'e'], ['l' 'l' 'o']);
        assert!(context.after_cursor_matches_text("llo"))
    }

    #[test]
    fn before_cursor_matches_empty_text() {
        assert!(make_cursor_char_context!([], []).before_cursor_matches_text(""));

        assert!(make_cursor_char_context!([], highlight = [], []).before_cursor_matches_text(""));
    }

    #[test]
    fn after_cursor_matches_empty_text() {
        assert!(make_cursor_char_context!([], []).after_cursor_matches_text(""));

        assert!(make_cursor_char_context!([], highlight = [], []).after_cursor_matches_text(""));
    }

    #[test]
    fn before_cursor_matches_empty() {
        assert!(make_cursor_char_context!([], []).before_cursor_matches_chars(std::iter::empty()));

        assert!(
            make_cursor_char_context!([], highlight = [], [])
                .before_cursor_matches_chars(std::iter::empty())
        );
    }

    #[test]
    fn after_cursor_matches_empty_with_char() {
        assert!(
            make_cursor_char_context!([], ['d']).after_cursor_matches_chars(std::iter::empty())
        );

        assert!(
            make_cursor_char_context!([], highlight = [], ['d'])
                .after_cursor_matches_chars(std::iter::empty())
        );
    }

    #[test]
    fn before_cursor_matches_empty_text_with_char() {
        assert!(make_cursor_char_context!(['d'], []).before_cursor_matches_text(""));

        assert!(
            make_cursor_char_context!(['d'], highlight = [], []).before_cursor_matches_text("")
        );
    }

    #[test]
    fn after_cursor_matches_empty_text_with_char() {
        assert!(make_cursor_char_context!([], ['d']).after_cursor_matches_text(""));

        assert!(make_cursor_char_context!([], highlight = [], ['d']).after_cursor_matches_text(""));
    }

    #[test]
    fn before_cursor_matches_empty_with_char() {
        assert!(
            make_cursor_char_context!(['d'], []).before_cursor_matches_chars(std::iter::empty())
        );

        assert!(
            make_cursor_char_context!(['d'], highlight = [], [])
                .before_cursor_matches_chars(std::iter::empty())
        );
    }
}
