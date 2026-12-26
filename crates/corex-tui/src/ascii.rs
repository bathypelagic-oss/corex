use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use crate::theme::Theme;

/// Solid, static satin-gray style for the geometric "C" emblem (see [`emblem`]).
fn chevron_style() -> Style {
    Style::default()
        .fg(Color::Rgb(155, 165, 178))
        .add_modifier(Modifier::BOLD)
}

fn chevron_style_for(theme: &Theme) -> Style {
    if theme.text_on_selected == Color::Black {
        Style::default().fg(theme.muted).add_modifier(Modifier::BOLD)
    } else {
        chevron_style()
    }
}

/// The two rows of the "C" emblem, in the glyphs this terminal draws as a solid shape.
///
/// `◢◤ / ◥◣` only join into one chevron where the terminal draws those shapes itself (kitty).
/// Taken from a font, they are small centred triangles with gaps between them (Alacritty,
/// Termux). Alacritty draws the sextants (U+1FB00-1FB3B) itself, and block quadrants
/// (U+2596-259F) fill the cell in practically every terminal and font.
pub fn emblem() -> (&'static str, &'static str) {
    static EMBLEM: std::sync::OnceLock<(&'static str, &'static str)> = std::sync::OnceLock::new();
    *EMBLEM.get_or_init(|| emblem_for(&outer_terminal_name()))
}

fn emblem_for(term: &str) -> (&'static str, &'static str) {
    if term.contains("kitty") {
        ("◢◤", "◥◣")
    } else if term.contains("alacritty") {
        ("🬵🬆", "🬊🬱")
    } else {
        ("▗▞▘", "▝▚▖")
    }
}

/// Name of the terminal on screen. Each terminal sets `$TERM` afresh, while `KITTY_WINDOW_ID`
/// and the like leak into terminals launched from it, so `$TERM` wins. Inside tmux `$TERM`
/// names tmux itself, so tmux is asked for the terminal of its client.
fn outer_terminal_name() -> String {
    let term = std::env::var("TERM").unwrap_or_default();
    if term.contains("kitty") || term.contains("alacritty") {
        return term;
    }
    if std::env::var_os("TMUX").is_some() {
        let client = std::process::Command::new("tmux")
            .args(["display-message", "-p", "#{client_termname}"])
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output();
        if let Ok(out) = client {
            let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if out.status.success() && !name.is_empty() {
                return name;
            }
        }
    } else if std::env::var_os("ALACRITTY_WINDOW_ID").is_some() {
        // Alacritty without its terminfo installed reports a generic `xterm-256color`.
        return "alacritty".to_string();
    }
    term
}

pub fn shorten_model_for_mobile(model: &str) -> String {
    if model.contains("claude-3-7-sonnet") {
        "Claude 3.7".to_string()
    } else if model.contains("claude-3-5-sonnet") {
        "Claude 3.5".to_string()
    } else if model.contains("claude-3-5-haiku") {
        "Claude Haiku".to_string()
    } else if model.contains("gemini-3.8-flash") {
        "Gemini 3.8F".to_string()
    } else if model.contains("gemini-3.5-flash-lite") {
        "Gemini 3.5FL".to_string()
    } else if model.contains("gemini-3.5-flash") {
        "Gemini 3.5F".to_string()
    } else if model.contains("gemini-flash-latest") {
        "Gemini Flash".to_string()
    } else if model.contains("gemini-2.5-flash") {
        "Gemini 2.5F".to_string()
    } else if model.contains("gemini-2.0-flash") {
        "Gemini 2.0F".to_string()
    } else if model.contains("gemini-1.5-pro") {
        "Gemini 1.5P".to_string()
    } else if model.contains("deepseek-flash") || model.contains("deepseek-v4.1-flash") {
        "DeepSeek Flash".to_string()
    } else if model.contains("deepseek-pro") || model.contains("deepseek-v4-pro") {
        "DeepSeek Pro".to_string()
    } else if model.contains("llama-3.3-70b") {
        "Llama 3.3".to_string()
    } else if model.contains("codestral") {
        "Codestral".to_string()
    } else if model.len() > 18 {
        format!("{}…", corex_core::types::safe_truncate_str(model, 16))
    } else {
        model.to_string()
    }
}

#[allow(dead_code)]
fn pack_segments(emblem: Span<'static>, segments: Vec<Vec<Span<'static>>>, sep: Color, width: usize) -> Vec<Line<'static>> {
    let seg_width = |seg: &[Span<'static>]| seg.iter().map(|s| s.width()).sum::<usize>();
    let mut lines = Vec::new();
    let mut current = vec![Span::raw("  "), emblem, Span::raw("  ")];
    let mut used = 2 + current[1].width() + 2;
    let mut empty = true;
    for seg in segments {
        let w = seg_width(&seg);
        if !empty && used + 3 + w > width {
            lines.push(Line::from(std::mem::take(&mut current)));
            current.push(Span::raw(" ".repeat(BANNER_TEXT_COLUMN)));
            used = BANNER_TEXT_COLUMN;
            empty = true;
        }
        if !empty {
            current.push(Span::styled(" · ", Style::default().fg(sep)));
            used += 3;
        }
        used += w;
        current.extend(seg);
        empty = false;
    }
    lines.push(Line::from(current));
    lines
}

pub const BANNER_TEXT_COLUMN: usize = 12;

pub const BANNER_MUTED: Color = Color::Rgb(120, 130, 142);

/// Returns the current animation frame index (calm ~450ms step, zero allocations).
#[allow(dead_code)]
pub fn medusa_frame() -> usize {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    ((ms / 450) % 4) as usize
}

/// Canonical Bathypelagic Pixel Medusa rendered with Unicode half-blocks (`▀`, `▄`, `█`).
/// Returns 3 terminal rows (8×6 pixels) so it aligns cleanly beside the 3 header lines.
pub fn medusa_rows() -> [Vec<Span<'static>>; 3] {
    medusa_rows_at(0)
}

/// Same canonical Pixel Medusa at animation frame `frame` (0..4):
/// subtle tentacle tip sway and gentle core glow pulse.
pub fn medusa_rows_at(frame: usize) -> [Vec<Span<'static>>; 3] {
    const FRAMES: [[&str; 6]; 4] = [
        // Frame 0: neutral rest
        [
            "..MMMM..",
            ".MBWWBM.",
            "MBWWWWBM",
            "MMBBBBMM",
            "D.MB.M.D",
            ".D.M..D.",
        ],
        // Frame 1: slight rightward tentacle drift + bright core
        [
            "..MMMM..",
            ".MBWWBM.",
            "MBWWWWBM",
            "MMBWWBMM",
            ".D.MB.MD",
            "..D.M.D.",
        ],
        // Frame 2: bell pulse relaxed
        [
            "..MMMM..",
            ".MBWWBM.",
            "MBWWWWBM",
            "MMBBBBMM",
            "D.M.BM.D",
            ".D..M.D.",
        ],
        // Frame 3: slight leftward tentacle drift
        [
            "..MMMM..",
            ".MBWWBM.",
            "MBWWWWBM",
            "MMBBBBMM",
            "DM.BM.D.",
            "D..M..D.",
        ],
    ];
    let grid = FRAMES[frame % FRAMES.len()];

    let color_of = |ch: u8| -> Option<Color> {
        match ch {
            b'W' => Some(Color::Rgb(238, 245, 246)), // #eef5f6
            b'B' => Some(Color::Rgb(134, 207, 214)), // #86cfd6
            b'M' => Some(Color::Rgb(58, 139, 158)),  // #3a8b9e
            b'D' => Some(Color::Rgb(23, 73, 89)),    // #174959
            _ => None,
        }
    };

    let build_row = |top_idx: usize, bot_idx: usize| -> Vec<Span<'static>> {
        let top = grid[top_idx].as_bytes();
        let bot = grid[bot_idx].as_bytes();
        let mut spans = Vec::with_capacity(top.len());
        for i in 0..top.len() {
            match (color_of(top[i]), color_of(bot[i])) {
                (Some(t), Some(b)) if t == b => {
                    spans.push(Span::styled("█", Style::default().fg(t)));
                }
                (Some(t), Some(b)) => {
                    spans.push(Span::styled("▀", Style::default().fg(t).bg(b)));
                }
                (Some(t), None) => {
                    spans.push(Span::styled("▀", Style::default().fg(t)));
                }
                (None, Some(b)) => {
                    spans.push(Span::styled("▄", Style::default().fg(b)));
                }
                (None, None) => {
                    spans.push(Span::raw(" "));
                }
            }
        }
        spans
    };

    [build_row(0, 1), build_row(2, 3), build_row(4, 5)]
}

pub fn render_gradient_logo(
    version: &str,
    model: &str,
    authenticated: bool,
    local_mode: bool,
    update_notice: Option<&str>,
) -> Vec<Line<'static>> {
    render_gradient_logo_adaptive(version, model, authenticated, local_mode, update_notice, 120)
}

pub fn render_gradient_logo_adaptive(
    version: &str,
    model: &str,
    authenticated: bool,
    local_mode: bool,
    update_notice: Option<&str>,
    max_width: usize,
) -> Vec<Line<'static>> {
    render_gradient_logo_themed(
        version,
        model,
        authenticated,
        local_mode,
        update_notice,
        max_width,
        &Theme::dark(),
    )
}

pub fn render_gradient_logo_themed(
    version: &str,
    model: &str,
    authenticated: bool,
    local_mode: bool,
    update_notice: Option<&str>,
    max_width: usize,
    theme: &Theme,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();

    // Top padding line
    lines.push(Line::from(""));

    let cyan = theme.accent_cyan;
    let muted_gray = theme.muted;
    let sep_gray = theme.border_dim;

    let engine_mode = if local_mode { " (Local)" } else { "" };
    let is_compact = max_width < 65;

    let chevron = chevron_style_for(theme);
    let (emblem_top, emblem_bottom) = emblem();

    let medusa = medusa_rows();
    let muted = Style::default().fg(muted_gray);
    let local_tag = || Span::styled(engine_mode, Style::default().fg(theme.success));
    let title = vec![
        Span::styled("Corex", Style::default().fg(Color::Reset).add_modifier(Modifier::BOLD)),
        Span::styled(format!(" v{}", version), muted),
    ];
    let _ = chevron;
    let _ = (emblem_top, emblem_bottom);
    let mut row0_prefix = vec![Span::raw("  ")];
    row0_prefix.extend(medusa[0].clone());
    row0_prefix.push(Span::raw("  "));
    row0_prefix.extend(title);
    row0_prefix.push(Span::styled(" · ", Style::default().fg(sep_gray)));
    row0_prefix.push(Span::styled("bathypelagic", muted));
    lines.push(Line::from(row0_prefix));

    let shown_model = if is_compact { shorten_model_for_mobile(model) } else { model.to_string() };
    let mut model_seg = vec![Span::styled(shown_model, Style::default().fg(cyan))];
    if local_mode {
        model_seg.push(local_tag());
    }
    let mut segments = vec![model_seg, vec![Span::styled("/help", muted)], vec![Span::styled("/model", muted)]];
    if !authenticated && !local_mode {
        segments.push(vec![Span::styled(if is_compact { "/key" } else { "/key to connect" }, muted)]);
    }
    let mut row1_prefix = vec![Span::raw("  ")];
    row1_prefix.extend(medusa[1].clone());
    row1_prefix.push(Span::raw("  "));
    let mut first_seg = true;
    let mut used = BANNER_TEXT_COLUMN;
    let mut overflow_lines: Vec<Line<'static>> = Vec::new();
    for seg in segments {
        let w: usize = seg.iter().map(|s| s.width()).sum();
        if !first_seg && used + 3 + w > max_width {
            overflow_lines.push(Line::from(std::mem::replace(
                &mut row1_prefix,
                vec![Span::raw(" ".repeat(BANNER_TEXT_COLUMN))],
            )));
            used = BANNER_TEXT_COLUMN;
            first_seg = true;
        }
        if !first_seg {
            row1_prefix.push(Span::styled(" · ", Style::default().fg(sep_gray)));
            used += 3;
        }
        used += w;
        row1_prefix.extend(seg);
        first_seg = false;
    }
    if overflow_lines.is_empty() {
        lines.push(Line::from(row1_prefix));
    } else {
        lines.extend(overflow_lines);
        lines.push(Line::from(row1_prefix));
    }

    // Optional: Update notice
    if let Some(newer) = update_notice {
        if is_compact {
            lines.push(Line::from(vec![
                Span::styled("  Update: ", Style::default().fg(theme.warning).add_modifier(Modifier::BOLD)),
                Span::styled(format!("v{} → v{} ", version, newer), Style::default().fg(cyan).add_modifier(Modifier::BOLD)),
            ]));
        } else {
            lines.push(Line::from(vec![
                Span::styled("  Update available: ", Style::default().fg(theme.warning).add_modifier(Modifier::BOLD)),
                Span::styled(format!("v{} → v{} ", version, newer), Style::default().fg(cyan).add_modifier(Modifier::BOLD)),
                Span::styled("(run 'cx update' or update your terminal)", Style::default().fg(muted_gray)),
            ]));
        }
    }

    // Bottom padding line for clean breathing room above chat feed
    lines.push(Line::from(""));

    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chevron_style_is_solid_satin_gray() {
        assert_eq!(chevron_style().fg, Some(Color::Rgb(155, 165, 178)));
    }

    #[test]
    fn test_render_gradient_logo_no_bullet() {
        let lines = render_gradient_logo("0.2.0", "deepseek-flash", false, false, None);
        let full_text: String = lines.iter().flat_map(|l| l.spans.iter().map(|s| s.content.as_ref())).collect();
        
        // Assert no bullet glyphs like ● or ✦ at startup
        assert!(!full_text.contains('●'));
        assert!(!full_text.contains('✦'));
        assert!(full_text.contains("Corex"));
        assert!(full_text.contains("v0.2.0"));
        assert!(full_text.contains("bathypelagic"));
        assert!(full_text.contains("deepseek-flash"));
        assert!(full_text.contains("/help"));
        assert!(full_text.contains("/model"));
        assert!(full_text.contains('▀') || full_text.contains('█'));
    }

    #[test]
    fn test_emblem_matches_what_the_terminal_draws() {
        // kitty draws the wedges itself; Alacritty draws sextants; quadrants fill any cell.
        assert_eq!(emblem_for("xterm-kitty"), ("◢◤", "◥◣"));
        assert_eq!(emblem_for("alacritty"), ("🬵🬆", "🬊🬱"));
        assert_eq!(emblem_for("xterm-256color"), ("▗▞▘", "▝▚▖"));
        assert_eq!(emblem_for(""), ("▗▞▘", "▝▚▖"));
    }
}
