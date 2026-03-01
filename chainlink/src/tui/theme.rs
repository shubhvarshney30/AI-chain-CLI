use ratatui::style::{Color, Modifier, Style};

// ─── Base Colors ────────────────────────────────────────────
pub const BG: Color = Color::Rgb(17, 17, 27);
pub const SURFACE: Color = Color::Rgb(30, 30, 46);
pub const SURFACE_BRIGHT: Color = Color::Rgb(49, 50, 68);
pub const TEXT: Color = Color::Rgb(205, 214, 244);
pub const TEXT_DIM: Color = Color::Rgb(147, 153, 178);
pub const BORDER: Color = Color::Rgb(69, 71, 90);
pub const BORDER_HIGHLIGHT: Color = Color::Rgb(137, 180, 250);

// ─── Accent Colors ─────────────────────────────────────────
pub const ACCENT: Color = Color::Rgb(137, 180, 250);   // Blue
pub const ACCENT2: Color = Color::Rgb(203, 166, 247);   // Mauve
pub const ACCENT3: Color = Color::Rgb(148, 226, 213);   // Teal
pub const GREEN: Color = Color::Rgb(166, 227, 161);
pub const RED: Color = Color::Rgb(243, 139, 168);
pub const YELLOW: Color = Color::Rgb(249, 226, 175);
pub const ORANGE: Color = Color::Rgb(250, 179, 135);
pub const PINK: Color = Color::Rgb(245, 194, 231);

// ─── Tab Colors ─────────────────────────────────────────────
pub const TAB_COLORS: [Color; 4] = [ACCENT, ACCENT3, ACCENT2, ORANGE];

// ─── Priority Colors ───────────────────────────────────────
pub fn priority_color(priority: &str) -> Color {
    match priority {
        "critical" => RED,
        "high" => ORANGE,
        "medium" => YELLOW,
        "low" => GREEN,
        _ => TEXT_DIM,
    }
}

pub fn priority_icon(priority: &str) -> &'static str {
    match priority {
        "critical" => "◆",
        "high" => "●",
        "medium" => "◉",
        "low" => "○",
        _ => "·",
    }
}

// ─── Status Colors ─────────────────────────────────────────
pub fn status_color(status: &str) -> Color {
    match status {
        "open" => ACCENT3,
        "closed" => TEXT_DIM,
        "archived" => Color::Rgb(88, 91, 112),
        _ => TEXT_DIM,
    }
}

// ─── Label Colors ──────────────────────────────────────────
const LABEL_PALETTE: [Color; 8] = [
    Color::Rgb(137, 180, 250), // Blue
    Color::Rgb(203, 166, 247), // Mauve
    Color::Rgb(148, 226, 213), // Teal
    Color::Rgb(250, 179, 135), // Peach
    Color::Rgb(245, 194, 231), // Pink
    Color::Rgb(166, 227, 161), // Green
    Color::Rgb(249, 226, 175), // Yellow
    Color::Rgb(180, 190, 254), // Lavender
];

pub fn label_color(label: &str) -> Color {
    let hash: usize = label.bytes().map(|b| b as usize).sum();
    LABEL_PALETTE[hash % LABEL_PALETTE.len()]
}

// ─── Reusable Styles ───────────────────────────────────────
pub fn base_style() -> Style {
    Style::default().fg(TEXT).bg(BG)
}

pub fn dim_style() -> Style {
    Style::default().fg(TEXT_DIM)
}

pub fn highlight_style() -> Style {
    Style::default()
        .fg(BG)
        .bg(ACCENT)
        .add_modifier(Modifier::BOLD)
}

pub fn border_style() -> Style {
    Style::default().fg(BORDER)
}

pub fn border_highlight_style() -> Style {
    Style::default().fg(BORDER_HIGHLIGHT)
}

pub fn title_style() -> Style {
    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
}

pub fn header_style() -> Style {
    Style::default()
        .fg(ACCENT)
        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
}
