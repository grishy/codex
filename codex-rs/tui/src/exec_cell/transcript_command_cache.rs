//! Cache for syntax-highlighted commands rendered in the transcript overlay.
//!
//! Exec cells only append calls, and command text is immutable after insertion,
//! so call count and syntax theme revision fully identify the highlighted
//! commands. Width is intentionally excluded: wrapping remains a separate
//! render step and must respond to terminal resize.

use crate::render::highlight::syntax_theme_revision;
use ratatui::text::Line;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;

type HighlightedCommands = Arc<[Vec<Line<'static>>]>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TranscriptCommandCacheKey {
    syntax_theme_revision: u64,
    call_count: usize,
}

#[derive(Debug, Default)]
pub(super) struct TranscriptCommandCache {
    cached: Mutex<Option<(TranscriptCommandCacheKey, HighlightedCommands)>>,
}

impl TranscriptCommandCache {
    pub(super) fn get_or_highlight(
        &self,
        call_count: usize,
        highlight: impl FnOnce() -> Vec<Vec<Line<'static>>>,
    ) -> HighlightedCommands {
        let key = TranscriptCommandCacheKey {
            syntax_theme_revision: syntax_theme_revision(),
            call_count,
        };
        let mut cached = self.cached.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((cached_key, commands)) = cached.as_ref()
            && *cached_key == key
        {
            return Arc::clone(commands);
        }

        let commands: HighlightedCommands = highlight().into();
        *cached = Some((key, Arc::clone(&commands)));
        commands
    }
}

#[cfg(test)]
#[path = "transcript_command_cache_tests.rs"]
mod tests;
