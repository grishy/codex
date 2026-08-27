use super::*;
use crate::exec_cell::model::ExecCall;
use crate::exec_cell::model::ExecCell;
use crate::history_cell::HistoryCell;
use crate::render::highlight::syntax_theme_revision;
use codex_app_server_protocol::CommandExecutionSource as ExecCommandSource;
use pretty_assertions::assert_eq;
use ratatui::text::Line;

#[test]
fn transcript_reuses_highlighting_while_rewrapping_and_rendering_live_output() {
    let mut cell = ExecCell::new(
        ExecCall {
            call_id: "call-id".to_string(),
            command: vec!["bash".into(), "-lc".into(), "echo original".into()],
            parsed: Vec::new(),
            output: None,
            source: ExecCommandSource::Agent,
            start_time: None,
            duration: None,
            interaction_input: None,
        },
        /*animations_enabled*/ false,
    );
    let _ = cell.transcript_lines(/*width*/ 80);
    {
        // Make cache reuse observable: a direct re-highlight would render
        // "echo original" instead of this sentinel.
        let mut cached = cell
            .transcript_command_cache
            .cached
            .lock()
            .expect("cache lock");
        cached.as_mut().expect("cached commands").1 = vec![vec![Line::from("cache hit")]].into();
    }
    assert!(cell.append_output("call-id", "ok"));

    let rendered = |width| {
        cell.transcript_lines(width)
            .iter()
            .map(|line| {
                line.spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
    };

    assert_eq!(rendered(80), vec!["$ cache hit", "ok"]);
    assert_eq!(rendered(10), vec!["$ cache", "    hit", "ok"]);
}

#[test]
fn appended_call_replaces_cached_commands() {
    let cache = TranscriptCommandCache::default();
    let _ = cache.get_or_highlight(
        /*call_count*/ 1,
        || vec![vec![Line::from("echo first")]],
    );

    let actual = cache.get_or_highlight(/*call_count*/ 2, || {
        vec![
            vec![Line::from("echo first")],
            vec![Line::from("echo second")],
        ]
    });
    let expected: HighlightedCommands = vec![
        vec![Line::from("echo first")],
        vec![Line::from("echo second")],
    ]
    .into();

    assert_eq!(actual, expected);
}

#[test]
fn syntax_theme_revision_replaces_cached_commands() {
    let cache = TranscriptCommandCache::default();
    let _ = cache.get_or_highlight(
        /*call_count*/ 1,
        || vec![vec![Line::from("old theme")]],
    );
    {
        let mut cached = cache.cached.lock().expect("cache lock");
        cached
            .as_mut()
            .expect("cached commands")
            .0
            .syntax_theme_revision = syntax_theme_revision().wrapping_sub(1);
    }

    let actual = cache.get_or_highlight(
        /*call_count*/ 1,
        || vec![vec![Line::from("current theme")]],
    );
    let expected: HighlightedCommands = vec![vec![Line::from("current theme")]].into();

    assert_eq!(actual, expected);
}
