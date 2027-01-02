//! macOS NSTextInputClient leaf.

use super::*;

/// UTF-16 character range mirroring AppKit's `NSRange` for `NSTextInputClient`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NsRange {
    pub location: usize,
    pub length: usize,
}

impl NsRange {
    /// Returns the exclusive UTF-16 end offset, or `None` on overflow.
    #[must_use]
    pub const fn end(&self) -> Option<usize> {
        self.location.checked_add(self.length)
    }
}

/// Typed event dispatched into [`MacOsTextInputClient::apply_event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MacOsTextInputEvent {
    SetMarkedText {
        text: String,
        selected_range: NsRange,
    },
    InsertText {
        text: String,
    },
    UnmarkText,
    SetImeEnabled(bool),
}

/// Safe Rust macOS `NSTextInputClient` with marked text at the end of the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacOsTextInputClient {
    ime_enabled: bool,
    // Keep the marked suffix contiguous for borrowed queries across the boundary.
    document: String,
    committed_bytes: usize,
    marked_range: Option<NsRange>,
    selected_range: NsRange,
    buffer_rev: u64,
}

impl MacOsTextInputClient {
    /// Creates a new macOS text input client with the given IME enable state.
    #[must_use]
    pub const fn new(ime_enabled: bool) -> Self {
        Self {
            ime_enabled,
            document: String::new(),
            committed_bytes: 0,
            marked_range: None,
            selected_range: NsRange {
                location: 0,
                length: 0,
            },
            buffer_rev: 0,
        }
    }

    /// Reports whether active uncommitted marked (`preedit`) text is present.
    #[must_use]
    pub const fn has_marked_text(&self) -> bool {
        self.marked_range.is_some()
    }

    /// Returns the marked range in document UTF-16 units, if any.
    #[must_use]
    pub const fn marked_range(&self) -> Option<NsRange> {
        self.marked_range
    }

    /// Returns the selection in document UTF-16 units, including the marked text.
    #[must_use]
    pub const fn selected_range(&self) -> NsRange {
        self.selected_range
    }

    /// Enables or disables IME composition, clearing active marked text when disabled.
    pub fn set_ime_enabled(&mut self, enabled: bool) {
        self.ime_enabled = enabled;
        if !enabled {
            self.unmark_text();
        }
    }

    /// Replaces the mark. The UTF-16 selection starts relative to the new mark.
    ///
    /// Invalid ranges leave the current selection, mark, and revision intact.
    pub fn set_marked_text(
        &mut self,
        text: impl Into<String>,
        selected_range: NsRange,
    ) -> Result<(), OsLeafError> {
        if !self.ime_enabled {
            return Ok(());
        }
        self.set_marked_str(&text.into(), selected_range)
    }

    fn set_marked_str(&mut self, text: &str, selected_range: NsRange) -> Result<(), OsLeafError> {
        if text.len() > MAX_WIRE_STRING_BYTES {
            return Err(OsLeafError::StringTooLong(text.len()));
        }
        let utf16_len = text.encode_utf16().count();
        if selected_range.location > utf16_len {
            return Err(OsLeafError::OutOfBounds {
                offset: selected_range.location,
                len: utf16_len,
            });
        }
        if utf16_to_utf8_offset(text, selected_range.location).is_none() {
            return Err(OsLeafError::SplitSurrogate(selected_range.location));
        }
        let Some(end) = selected_range.end() else {
            return Err(OsLeafError::OutOfBounds {
                offset: usize::MAX,
                len: utf16_len,
            });
        };
        if end > utf16_len {
            return Err(OsLeafError::OutOfBounds {
                offset: end,
                len: utf16_len,
            });
        }
        if utf16_to_utf8_offset(text, end).is_none() {
            return Err(OsLeafError::SplitSurrogate(end));
        }
        self.unmark_text();
        if !text.is_empty() {
            self.document.push_str(text);
            let location = self.selected_range.location;
            self.marked_range = Some(NsRange {
                location,
                length: utf16_len,
            });
            self.selected_range = NsRange {
                location: location + selected_range.location,
                length: selected_range.length,
            };
        }
        Ok(())
    }

    /// Cancels the mark and restores the caret at the committed end without a revision change.
    pub fn unmark_text(&mut self) {
        if let Some(mark) = self.marked_range.take() {
            self.document.truncate(self.committed_bytes);
            self.selected_range = NsRange {
                location: mark.location,
                length: 0,
            };
        }
    }

    /// Commits text into the document buffer and increments `buffer_rev` once.
    pub fn insert_text(&mut self, text: impl Into<String>) -> bool {
        self.ime_enabled && self.insert_str(&text.into())
    }

    fn insert_str(&mut self, text: &str) -> bool {
        self.unmark_text();
        self.document.push_str(text);
        self.committed_bytes = self.document.len();
        self.selected_range.location += text.encode_utf16().count();
        self.buffer_rev = self.buffer_rev.saturating_add(1);
        true
    }

    /// Returns geometry for a document UTF-16 range, including the marked text.
    #[must_use]
    pub fn first_rect_for_character_range(
        &self,
        range: NsRange,
        cell_w: i32,
        cell_h: i32,
    ) -> OsCaretRect {
        nstext_first_rect(&self.document, range.location, range.length, cell_w, cell_h)
    }

    /// Borrows a document UTF-16 range, including ranges that cross into the mark.
    #[must_use]
    pub fn attributed_substring_for_proposed_range(&self, range: NsRange) -> Option<&str> {
        let end = range.end()?;
        let b0 = utf16_to_utf8_offset(&self.document, range.location)?;
        let b1 = utf16_to_utf8_offset(&self.document, end)?;
        self.document.get(b0..b1)
    }

    /// Dispatches one typed macOS text input event; returns `Ok(true)` only on commit.
    pub fn apply_event(&mut self, ev: &MacOsTextInputEvent) -> Result<bool, OsLeafError> {
        match ev {
            MacOsTextInputEvent::SetImeEnabled(enabled) => {
                self.set_ime_enabled(*enabled);
                Ok(false)
            }
            _ if !self.ime_enabled => Ok(false),
            MacOsTextInputEvent::SetMarkedText {
                text,
                selected_range,
            } => {
                self.set_marked_str(text, *selected_range)?;
                Ok(false)
            }
            MacOsTextInputEvent::InsertText { text } => Ok(self.insert_str(text)),
            MacOsTextInputEvent::UnmarkText => {
                self.unmark_text();
                Ok(false)
            }
        }
    }
}

impl OsImeLeaf for MacOsTextInputClient {
    fn set_ime_enabled(&mut self, enabled: bool) {
        self.set_ime_enabled(enabled);
    }

    fn is_ime_enabled(&self) -> bool {
        self.ime_enabled
    }

    fn preedit(&self) -> &str {
        &self.document[self.committed_bytes..]
    }

    fn committed(&self) -> &str {
        &self.document[..self.committed_bytes]
    }

    fn buffer_rev(&self) -> u64 {
        self.buffer_rev
    }

    /// Places the caret at the start of the selection in document UTF-16 units.
    fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect {
        nstext_first_rect(
            &self.document,
            self.selected_range.location,
            0,
            cell_w,
            cell_h,
        )
    }
}
