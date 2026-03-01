use chrono::Utc;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, Clear, List, ListItem, Padding, Paragraph, Row,
        Table, Tabs, Wrap,
    },
    Frame,
};
use unicode_width::UnicodeWidthStr;

use super::app::{ActiveTab, App, InputMode, Popup};
use super::theme;

// ─── Main render function ──────────────────────────────────
pub fn render(f: &mut Frame, app: &App) {
    let size = f.area();

    // Background fill
    f.render_widget(
        Block::default().style(theme::base_style()),
        size,
    );

    // Layout: header bar | content | footer
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Tab bar
            Constraint::Min(10),  // Content
            Constraint::Length(1), // Status bar
        ])
        .split(size);

    render_tabs(f, app, chunks[0]);
    render_content(f, app, chunks[1]);
    render_status_bar(f, app, chunks[2]);

    // Render popup on top
    match app.popup {
        Popup::Help => render_help_popup(f, size),
        Popup::CreateIssue => render_create_popup(f, app, size),
        Popup::ConfirmDelete => render_confirm_popup(f, app, size),
        Popup::AddLabel => render_label_popup(f, app, size),
        Popup::None => {}
    }
}

// ─── Tab Bar ───────────────────────────────────────────────
fn render_tabs(f: &mut Frame, app: &App, area: Rect) {
    let titles: Vec<Line> = [
        ActiveTab::Dashboard,
        ActiveTab::Issues,
        ActiveTab::Milestones,
        ActiveTab::SessionTab,
    ]
    .iter()
    .enumerate()
    .map(|(i, tab)| {
        let color = theme::TAB_COLORS[i];
        Line::from(Span::styled(tab.label(), Style::default().fg(color)))
    })
    .collect();

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(theme::border_style())
                .title(Span::styled(
                    " 🔗 CHAINLINK ",
                    Style::default()
                        .fg(theme::ACCENT)
                        .add_modifier(Modifier::BOLD),
                )),
        )
        .select(app.active_tab.index())
        .style(theme::dim_style())
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )
        .divider(Span::styled(" │ ", theme::border_style()));

    f.render_widget(tabs, area);
}

// ─── Content dispatch ──────────────────────────────────────
fn render_content(f: &mut Frame, app: &App, area: Rect) {
    match app.active_tab {
        ActiveTab::Dashboard => render_dashboard(f, app, area),
        ActiveTab::Issues => render_issues(f, app, area),
        ActiveTab::Milestones => render_milestones(f, app, area),
        ActiveTab::SessionTab => render_session(f, app, area),
    }
}

// ─── Status Bar ────────────────────────────────────────────
fn render_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let mode_span = match app.input_mode {
        InputMode::Normal => Span::styled(" NORMAL ", Style::default().fg(theme::BG).bg(theme::ACCENT).add_modifier(Modifier::BOLD)),
        InputMode::Search => Span::styled(" SEARCH ", Style::default().fg(theme::BG).bg(theme::YELLOW).add_modifier(Modifier::BOLD)),
        InputMode::CreateTitle | InputMode::CreateDesc => Span::styled(" INSERT ", Style::default().fg(theme::BG).bg(theme::GREEN).add_modifier(Modifier::BOLD)),
    };

    let session_str = if let Some(ref s) = app.current_session {
        let dur = Utc::now() - s.started_at;
        format!("Session #{} • {}m", s.id, dur.num_minutes())
    } else {
        "No session".to_string()
    };

    let timer_str = if let Some((_id, started)) = app.active_timer {
        let dur = Utc::now() - started;
        format!("⏱ {:02}:{:02}:{:02}", dur.num_hours(), dur.num_minutes() % 60, dur.num_seconds() % 60)
    } else {
        String::new()
    };

    let right = format!(" {} │ {} │ ? help │ q quit ", session_str, timer_str);
    let right_w = right.width();
    let left_w = area.width as usize;
    let pad = if left_w > right_w + 12 {
        left_w - right_w - 12
    } else {
        0
    };

    let bar = Line::from(vec![
        Span::raw(" "),
        mode_span,
        Span::styled(format!("{:>width$}", "", width = pad), theme::dim_style()),
        Span::styled(right, theme::dim_style()),
    ]);

    f.render_widget(
        Paragraph::new(bar).style(Style::default().bg(theme::SURFACE)),
        area,
    );
}

// ═══════════════════════════════════════════════════════════
// ██ DASHBOARD TAB
// ═══════════════════════════════════════════════════════════
fn render_dashboard(f: &mut Frame, app: &App, area: Rect) {
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .margin(1)
        .split(area);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),  // Session card
            Constraint::Length(8),  // Priority breakdown
            Constraint::Min(4),    // Ready issues
        ])
        .split(main_chunks[0]);

    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),  // Timer
            Constraint::Length(8),  // Recommendation
            Constraint::Min(4),    // Stats
        ])
        .split(main_chunks[1]);

    // ── Session Card ──
    let session_lines = if let Some(ref s) = app.current_session {
        let dur = Utc::now() - s.started_at;
        let working = s
            .active_issue_id
            .map(|_id| format!("Working on: #{}", _id))
            .unwrap_or_else(|| "Working on: (none)".to_string());
        let action = s
            .last_action
            .clone()
            .unwrap_or_else(|| "—".to_string());
        vec![
            Line::from(Span::styled(
                format!("  Session #{} • {} min active", s.id, dur.num_minutes()),
                Style::default().fg(theme::GREEN).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(format!("  {}", working), Style::default().fg(theme::TEXT))),
            Line::from(Span::styled(format!("  Last: {}", action), theme::dim_style())),
        ]
    } else {
        vec![
            Line::from(Span::styled(
                "  No active session",
                Style::default().fg(theme::TEXT_DIM),
            )),
            Line::from(Span::styled(
                "  Press 4 → s to start one",
                theme::dim_style(),
            )),
        ]
    };
    let session_block = Paragraph::new(session_lines)
        .block(make_block(" ⚡ Session "))
        .wrap(Wrap { trim: true });
    f.render_widget(session_block, left[0]);

    // ── Priority Breakdown ──
    let stats = &app.priority_stats;
    let total = (stats.critical + stats.high + stats.medium + stats.low).max(1);
    let bar_lines = vec![
        priority_bar("Critical", stats.critical, total, theme::RED),
        priority_bar("High    ", stats.high, total, theme::ORANGE),
        priority_bar("Medium  ", stats.medium, total, theme::YELLOW),
        priority_bar("Low     ", stats.low, total, theme::GREEN),
    ];
    let prio_block = Paragraph::new(bar_lines)
        .block(make_block(" Priority Breakdown "));
    f.render_widget(prio_block, left[1]);

    // ── Ready Issues ──
    let ready_items: Vec<ListItem> = app
        .ready_issues
        .iter()
        .take(10)
        .map(|i| {
            let icon = theme::priority_icon(&i.priority);
            let color = theme::priority_color(&i.priority);
            ListItem::new(Line::from(vec![
                Span::styled(format!("  {} ", icon), Style::default().fg(color)),
                Span::styled(format!("#{:<4} ", i.id), theme::dim_style()),
                Span::styled(&i.title, Style::default().fg(theme::TEXT)),
            ]))
        })
        .collect();
    let ready_title = format!(" Ready to Work ({}) ", app.ready_issues.len());
    let ready_list = List::new(ready_items)
        .block(make_block(&ready_title));
    f.render_widget(ready_list, left[2]);

    // ── Timer Card ──
    let timer_lines = if let Some((issue_id, started)) = app.active_timer {
        let dur = Utc::now() - started;
        let spinner = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
        let spin = spinner[(app.tick as usize / 2) % spinner.len()];
        vec![
            Line::from(Span::styled(
                format!("  {} Running — #{}", spin, issue_id),
                Style::default().fg(theme::GREEN).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                format!("  {:02}:{:02}:{:02}", dur.num_hours(), dur.num_minutes() % 60, dur.num_seconds() % 60),
                Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled("  t to stop", theme::dim_style())),
        ]
    } else {
        vec![
            Line::from(Span::styled("  No active timer", theme::dim_style())),
            Line::from(Span::styled("  t to start", theme::dim_style())),
        ]
    };
    let timer_block = Paragraph::new(timer_lines).block(make_block(" ⏱ Timer "));
    f.render_widget(timer_block, right[0]);

    // ── Next Recommendation ──
    let next_lines = if let Some(ref issue) = app.next_issue {
        let icon = theme::priority_icon(&issue.priority);
        let color = theme::priority_color(&issue.priority);
        let mut lines = vec![
            Line::from(vec![
                Span::styled(format!("  {} ", icon), Style::default().fg(color)),
                Span::styled(format!("#{} ", issue.id), Style::default().fg(theme::ACCENT)),
                Span::styled(format!("[{}]", issue.priority), Style::default().fg(color)),
            ]),
            Line::from(Span::styled(format!("  {}", issue.title), Style::default().fg(theme::TEXT))),
        ];
        if let Some((c, t)) = app.next_progress {
            lines.push(Line::from(Span::styled(
                format!("  Progress: {}/{} subissues", c, t),
                theme::dim_style(),
            )));
        }
        lines.push(Line::from(Span::styled("  Enter to jump", theme::dim_style())));
        lines
    } else {
        vec![Line::from(Span::styled("  No recommendations", theme::dim_style()))]
    };
    let next_block = Paragraph::new(next_lines).block(make_block(" ✦ Next Up "));
    f.render_widget(next_block, right[1]);

    // ── Stats ──
    let stats_lines = vec![
        Line::from(vec![
            Span::styled("  Open:   ", theme::dim_style()),
            Span::styled(format!("{}", app.total_open), Style::default().fg(theme::ACCENT3).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  Closed: ", theme::dim_style()),
            Span::styled(format!("{}", app.total_closed), Style::default().fg(theme::TEXT_DIM)),
        ]),
        Line::from(vec![
            Span::styled("  Milestones: ", theme::dim_style()),
            Span::styled(format!("{}", app.milestones.len()), Style::default().fg(theme::ACCENT2)),
        ]),
    ];
    let stats_block = Paragraph::new(stats_lines).block(make_block(" 📊 Overview "));
    f.render_widget(stats_block, right[2]);
}

fn priority_bar(label: &str, count: usize, total: usize, color: ratatui::style::Color) -> Line<'_> {
    let ratio = if total > 0 { count as f64 / total as f64 } else { 0.0 };
    let bar_width = 20;
    let filled = (ratio * bar_width as f64) as usize;
    let bar: String = "█".repeat(filled) + &"░".repeat(bar_width - filled);
    Line::from(vec![
        Span::styled(format!("  {} ", label), theme::dim_style()),
        Span::styled(bar, Style::default().fg(color)),
        Span::styled(format!(" {}", count), Style::default().fg(color).add_modifier(Modifier::BOLD)),
    ])
}

// ═══════════════════════════════════════════════════════════
// ██ ISSUES TAB
// ═══════════════════════════════════════════════════════════
fn render_issues(f: &mut Frame, app: &App, area: Rect) {
    if app.show_detail {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(area);
        render_issue_list(f, app, chunks[0]);
        render_issue_detail(f, app, chunks[1]);
    } else {
        render_issue_list(f, app, area);
    }
}

fn render_issue_list(f: &mut Frame, app: &App, area: Rect) {
    let filter_label = format!(" Issues ({}) [f: {}] ", app.filtered_issues.len(), app.issue_filter_status);
    let search_info = if app.input_mode == InputMode::Search {
        format!("  🔍 {}_", app.search_query)
    } else if !app.search_query.is_empty() {
        format!("  🔍 {} (Esc clear)", app.search_query)
    } else {
        "  / to search".to_string()
    };

    let header = Row::new(vec![
        "  ID", "PRI", "TITLE", "LABELS", "STATUS", "AGE",
    ])
    .style(theme::header_style())
    .height(1);

    let rows: Vec<Row> = app
        .filtered_issues
        .iter()
        .enumerate()
        .map(|(i, issue)| {
            let icon = theme::priority_icon(&issue.priority);
            let _pcolor = theme::priority_color(&issue.priority);
            let _scolor = theme::status_color(&issue.status);
            let labels = app
                .issue_labels
                .get(&issue.id)
                .map(|l| l.join(", "))
                .unwrap_or_default();
            let age = format_age(issue.created_at);

            let selected = i == app.issue_index;
            let style = if selected {
                Style::default().bg(theme::SURFACE_BRIGHT).fg(theme::TEXT)
            } else {
                Style::default().fg(theme::TEXT)
            };

            Row::new(vec![
                format!("  #{}", issue.id),
                format!("{} {}", icon, issue.priority),
                issue.title.clone(),
                labels,
                issue.status.clone(),
                age,
            ])
            .style(style)
            .height(1)
        })
        .collect();

    let widths = [
        Constraint::Length(7),
        Constraint::Length(12),
        Constraint::Percentage(40),
        Constraint::Percentage(20),
        Constraint::Length(9),
        Constraint::Length(6),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(theme::border_highlight_style())
                .title(Span::styled(
                    filter_label,
                    theme::title_style(),
                ))
                .title_bottom(Line::from(Span::styled(
                    search_info,
                    theme::dim_style(),
                )))
                .padding(Padding::new(0, 0, 0, 0)),
        )
        .row_highlight_style(theme::highlight_style());

    f.render_widget(table, area);
}

fn render_issue_detail(f: &mut Frame, app: &App, area: Rect) {
    let issue = match app.selected_issue() {
        Some(i) => i,
        None => {
            let placeholder = Paragraph::new("  Select an issue")
                .style(theme::dim_style())
                .block(make_block(" Detail "));
            f.render_widget(placeholder, area);
            return;
        }
    };

    let mut lines: Vec<Line> = Vec::new();

    // Header
    lines.push(Line::from(vec![
        Span::styled(
            format!("  #{} ", issue.id),
            Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            &issue.title,
            Style::default().fg(theme::TEXT).add_modifier(Modifier::BOLD),
        ),
    ]));
    lines.push(Line::from(""));

    // Priority & Status
    let pcolor = theme::priority_color(&issue.priority);
    let scolor = theme::status_color(&issue.status);
    lines.push(Line::from(vec![
        Span::styled("  Priority: ", theme::dim_style()),
        Span::styled(
            format!("{} {}", theme::priority_icon(&issue.priority), issue.priority),
            Style::default().fg(pcolor).add_modifier(Modifier::BOLD),
        ),
        Span::styled("   Status: ", theme::dim_style()),
        Span::styled(&issue.status, Style::default().fg(scolor)),
    ]));

    // Labels
    if let Some(labels) = app.issue_labels.get(&issue.id) {
        let label_spans: Vec<Span> = labels
            .iter()
            .map(|l| {
                Span::styled(
                    format!(" {} ", l),
                    Style::default()
                        .fg(theme::BG)
                        .bg(theme::label_color(l))
                        .add_modifier(Modifier::BOLD),
                )
            })
            .collect();
        let mut spans = vec![Span::styled("  Labels: ", theme::dim_style())];
        for (i, s) in label_spans.into_iter().enumerate() {
            if i > 0 {
                spans.push(Span::raw(" "));
            }
            spans.push(s);
        }
        lines.push(Line::from(spans));
    }

    // Created
    lines.push(Line::from(Span::styled(
        format!("  Created: {}", issue.created_at.format("%Y-%m-%d %H:%M")),
        theme::dim_style(),
    )));
    lines.push(Line::from(""));

    // Description
    if let Some(desc) = &issue.description {
        lines.push(Line::from(Span::styled(
            "  Description",
            Style::default().fg(theme::ACCENT2).add_modifier(Modifier::BOLD),
        )));
        for line in desc.lines() {
            lines.push(Line::from(Span::styled(format!("  {}", line), Style::default().fg(theme::TEXT))));
        }
        lines.push(Line::from(""));
    }

    // Subissues
    if !app.detail_subissues.is_empty() {
        let closed = app.detail_subissues.iter().filter(|s| s.status == "closed").count();
        lines.push(Line::from(Span::styled(
            format!("  Subissues ({}/{})", closed, app.detail_subissues.len()),
            Style::default().fg(theme::ACCENT3).add_modifier(Modifier::BOLD),
        )));
        for sub in &app.detail_subissues {
            let check = if sub.status == "closed" { "✓" } else { " " };
            let color = if sub.status == "closed" { theme::TEXT_DIM } else { theme::TEXT };
            lines.push(Line::from(vec![
                Span::styled(format!("  [{}] ", check), Style::default().fg(theme::GREEN)),
                Span::styled(format!("#{} {}", sub.id, sub.title), Style::default().fg(color)),
            ]));
        }
        lines.push(Line::from(""));
    }

    // Blockers
    if !app.detail_blockers.is_empty() {
        lines.push(Line::from(Span::styled(
            "  ⛔ Blocked by",
            Style::default().fg(theme::RED).add_modifier(Modifier::BOLD),
        )));
        for bid in &app.detail_blockers {
            lines.push(Line::from(Span::styled(format!("  #{}", bid), Style::default().fg(theme::RED))));
        }
        lines.push(Line::from(""));
    }

    // Time
    if app.detail_time > 0 {
        let h = app.detail_time / 3600;
        let m = (app.detail_time % 3600) / 60;
        lines.push(Line::from(vec![
            Span::styled("  Time: ", theme::dim_style()),
            Span::styled(
                format!("{}h {}m", h, m),
                Style::default().fg(theme::ORANGE).add_modifier(Modifier::BOLD),
            ),
        ]));
        lines.push(Line::from(""));
    }

    // Comments
    if !app.detail_comments.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("  Comments ({})", app.detail_comments.len()),
            Style::default().fg(theme::PINK).add_modifier(Modifier::BOLD),
        )));
        for c in &app.detail_comments {
            let age = format_age(c.created_at);
            lines.push(Line::from(vec![
                Span::styled(format!("  › "), Style::default().fg(theme::ACCENT)),
                Span::styled(&c.content, Style::default().fg(theme::TEXT)),
                Span::styled(format!(" — {}", age), theme::dim_style()),
            ]));
        }
    }

    // Related
    if !app.detail_related.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "  Related Issues",
            Style::default().fg(theme::ACCENT2).add_modifier(Modifier::BOLD),
        )));
        for r in &app.detail_related {
            lines.push(Line::from(Span::styled(
                format!("  #{} {}", r.id, r.title),
                Style::default().fg(theme::TEXT),
            )));
        }
    }

    let detail = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(theme::border_highlight_style())
                .title(Span::styled(
                    format!(" Detail: #{} ", issue.id),
                    theme::title_style(),
                ))
                .padding(Padding::new(0, 1, 1, 0)),
        )
        .scroll((app.detail_scroll, 0))
        .wrap(Wrap { trim: false });

    f.render_widget(detail, area);
}

// ═══════════════════════════════════════════════════════════
// ██ MILESTONES TAB
// ═══════════════════════════════════════════════════════════
fn render_milestones(f: &mut Frame, app: &App, area: Rect) {
    if app.milestones.is_empty() {
        let msg = Paragraph::new("  No milestones yet. Use `chainlink milestone create` to add one.")
            .style(theme::dim_style())
            .block(make_block(" 🎯 Milestones "));
        f.render_widget(msg, area);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(area);

    // Milestone list with progress gauges
    let items: Vec<ListItem> = app
        .milestones
        .iter()
        .enumerate()
        .map(|(i, ms)| {
            let selected = i == app.milestone_index;
            let style = if selected {
                Style::default().bg(theme::SURFACE_BRIGHT).fg(theme::TEXT).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme::TEXT)
            };
            let status_color = theme::status_color(&ms.status);
            ListItem::new(Line::from(vec![
                Span::styled(
                    if selected { " ▸ " } else { "   " },
                    Style::default().fg(theme::ACCENT),
                ),
                Span::styled(format!("#{} ", ms.id), theme::dim_style()),
                Span::styled(&ms.name, style),
                Span::raw(" "),
                Span::styled(format!("[{}]", ms.status), Style::default().fg(status_color)),
            ]))
        })
        .collect();

    let ms_list = List::new(items).block(make_block(" 🎯 Milestones "));
    f.render_widget(ms_list, chunks[0]);

    // Selected milestone detail
    if let Some(ms) = app.milestones.get(app.milestone_index) {
        let total = app.milestone_issues.len();
        let closed = app.milestone_issues.iter().filter(|i| i.status == "closed").count();
        let ratio = if total > 0 { closed as f64 / total as f64 } else { 0.0 };

        let mut lines: Vec<Line> = Vec::new();
        lines.push(Line::from(Span::styled(
            format!("  {}", ms.name),
            Style::default().fg(theme::ACCENT2).add_modifier(Modifier::BOLD),
        )));
        if let Some(desc) = &ms.description {
            lines.push(Line::from(Span::styled(format!("  {}", desc), theme::dim_style())));
        }
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("  Progress: {}/{} ({:.0}%)", closed, total, ratio * 100.0),
            Style::default().fg(theme::ACCENT3),
        )));
        lines.push(Line::from(""));

        for issue in &app.milestone_issues {
            let check = if issue.status == "closed" { "✓" } else { " " };
            let color = if issue.status == "closed" { theme::TEXT_DIM } else { theme::TEXT };
            let pcolor = theme::priority_color(&issue.priority);
            lines.push(Line::from(vec![
                Span::styled(format!("  [{}] ", check), Style::default().fg(theme::GREEN)),
                Span::styled(
                    format!("{} ", theme::priority_icon(&issue.priority)),
                    Style::default().fg(pcolor),
                ),
                Span::styled(format!("#{} {}", issue.id, issue.title), Style::default().fg(color)),
            ]));
        }

        let ms_title = format!(" Milestone #{} ", ms.id);
        let detail = Paragraph::new(lines)
            .block(make_block(&ms_title))
            .wrap(Wrap { trim: false });
        f.render_widget(detail, chunks[1]);
    }
}

// ═══════════════════════════════════════════════════════════
// ██ SESSION TAB
// ═══════════════════════════════════════════════════════════
fn render_session(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(7),  // Current session
            Constraint::Length(7),  // Last session
            Constraint::Min(4),    // Hints
        ])
        .split(area);

    // Current session
    let current_lines = if let Some(ref s) = app.current_session {
        let dur = Utc::now() - s.started_at;
        let working = s
            .active_issue_id
            .map(|id| format!("Working on: #{}", id))
            .unwrap_or_else(|| "(none)".to_string());
        vec![
            Line::from(Span::styled(
                format!("  Session #{} — ACTIVE", s.id),
                Style::default().fg(theme::GREEN).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                format!("  Started: {} ({}m ago)", s.started_at.format("%H:%M"), dur.num_minutes()),
                theme::dim_style(),
            )),
            Line::from(Span::styled(format!("  {}", working), Style::default().fg(theme::TEXT))),
            Line::from(Span::styled(
                format!("  Last action: {}", s.last_action.as_deref().unwrap_or("—")),
                theme::dim_style(),
            )),
        ]
    } else {
        vec![
            Line::from(Span::styled("  No active session", theme::dim_style())),
            Line::from(Span::styled("  Press s to start a new session", theme::dim_style())),
        ]
    };
    let current_block = Paragraph::new(current_lines)
        .block(make_block(" ⚡ Current Session "));
    f.render_widget(current_block, chunks[0]);

    // Last session
    let last_lines = if let Some(ref s) = app.last_session {
        let ended = s
            .ended_at
            .map(|e| e.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "?".to_string());
        let notes = s
            .handoff_notes
            .clone()
            .unwrap_or_else(|| "(no notes)".to_string());
        vec![
            Line::from(Span::styled(
                format!("  Session #{} — ended {}", s.id, ended),
                theme::dim_style(),
            )),
            Line::from(Span::styled(
                format!("  Handoff: {}", notes),
                Style::default().fg(theme::YELLOW),
            )),
        ]
    } else {
        vec![Line::from(Span::styled("  No previous sessions", theme::dim_style()))]
    };
    let last_block = Paragraph::new(last_lines)
        .block(make_block(" 📝 Previous Session "));
    f.render_widget(last_block, chunks[1]);

    // Hints
    let hint_lines = vec![
        Line::from(Span::styled("  Keyboard shortcuts:", Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled("  s    Start / End session", theme::dim_style())),
        Line::from(Span::styled("  t    Start / Stop timer", theme::dim_style())),
        Line::from(Span::styled("  ?    Show full help", theme::dim_style())),
    ];
    let hints = Paragraph::new(hint_lines)
        .block(make_block(" ℹ Hints "));
    f.render_widget(hints, chunks[2]);
}

// ═══════════════════════════════════════════════════════════
// ██ POPUPS
// ═══════════════════════════════════════════════════════════
fn render_help_popup(f: &mut Frame, area: Rect) {
    let popup_area = centered_rect(50, 60, area);
    f.render_widget(Clear, popup_area);

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled("  Navigation", Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled("  Tab / Shift+Tab    Switch tabs", theme::dim_style())),
        Line::from(Span::styled("  1-4                Jump to tab", theme::dim_style())),
        Line::from(Span::styled("  j/k  ↑/↓           Navigate list", theme::dim_style())),
        Line::from(Span::styled("  Enter              Open/close detail", theme::dim_style())),
        Line::from(Span::styled("  Esc                Close panel", theme::dim_style())),
        Line::from(""),
        Line::from(Span::styled("  Actions", Style::default().fg(theme::ACCENT3).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled("  /                  Search issues", theme::dim_style())),
        Line::from(Span::styled("  n                  New issue", theme::dim_style())),
        Line::from(Span::styled("  c                  Close issue", theme::dim_style())),
        Line::from(Span::styled("  r                  Reopen issue", theme::dim_style())),
        Line::from(Span::styled("  d                  Delete issue", theme::dim_style())),
        Line::from(Span::styled("  l                  Add label", theme::dim_style())),
        Line::from(Span::styled("  f                  Cycle filter", theme::dim_style())),
        Line::from(Span::styled("  t                  Start/stop timer", theme::dim_style())),
        Line::from(Span::styled("  s                  Session toggle (on Session tab)", theme::dim_style())),
        Line::from(""),
        Line::from(Span::styled("  q / Ctrl+C         Quit", Style::default().fg(theme::RED))),
        Line::from(""),
        Line::from(Span::styled("  Press any key to close", theme::dim_style())),
    ];

    let help = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme::ACCENT))
                .style(Style::default().bg(theme::SURFACE))
                .title(Span::styled(
                    " ⌨ Keyboard Shortcuts ",
                    Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD),
                )),
        )
        .wrap(Wrap { trim: false });

    f.render_widget(help, popup_area);
}

fn render_create_popup(f: &mut Frame, app: &App, area: Rect) {
    let popup_area = centered_rect(50, 40, area);
    f.render_widget(Clear, popup_area);

    let pcolor = theme::priority_color(&app.create_priority);
    let step = if app.input_mode == InputMode::CreateTitle {
        "Step 1/2: Enter title"
    } else {
        "Step 2/2: Description (Tab=priority, Enter=create)"
    };

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(format!("  {}", step), Style::default().fg(theme::ACCENT3))),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Title: ", theme::dim_style()),
            Span::styled(
                format!("{}_", app.create_title),
                Style::default().fg(theme::TEXT).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Desc:  ", theme::dim_style()),
            Span::styled(
                if app.input_mode == InputMode::CreateDesc { format!("{}_", app.create_desc) } else { app.create_desc.clone() },
                Style::default().fg(theme::TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Priority: ", theme::dim_style()),
            Span::styled(
                format!("{} {}", theme::priority_icon(&app.create_priority), app.create_priority),
                Style::default().fg(pcolor).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled("  Esc to cancel", theme::dim_style())),
    ];

    let create = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme::GREEN))
                .style(Style::default().bg(theme::SURFACE))
                .title(Span::styled(
                    " ✚ New Issue ",
                    Style::default().fg(theme::GREEN).add_modifier(Modifier::BOLD),
                )),
        )
        .wrap(Wrap { trim: false });

    f.render_widget(create, popup_area);
}

fn render_confirm_popup(f: &mut Frame, app: &App, area: Rect) {
    let popup_area = centered_rect(40, 20, area);
    f.render_widget(Clear, popup_area);

    let issue_title = app
        .selected_issue()
        .map(|i| format!("#{} {}", i.id, i.title))
        .unwrap_or_default();

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled("  Delete this issue?", Style::default().fg(theme::RED).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled(format!("  {}", issue_title), Style::default().fg(theme::TEXT))),
        Line::from(""),
        Line::from(Span::styled("  y = yes  /  any key = cancel", theme::dim_style())),
    ];

    let confirm = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme::RED))
                .style(Style::default().bg(theme::SURFACE))
                .title(Span::styled(
                    " ⚠ Confirm Delete ",
                    Style::default().fg(theme::RED).add_modifier(Modifier::BOLD),
                )),
        );

    f.render_widget(confirm, popup_area);
}

fn render_label_popup(f: &mut Frame, app: &App, area: Rect) {
    let popup_area = centered_rect(40, 20, area);
    f.render_widget(Clear, popup_area);

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled("  Enter label name:", theme::dim_style())),
        Line::from(Span::styled(
            format!("  {}_", app.label_input),
            Style::default().fg(theme::TEXT).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled("  Enter = add  /  Esc = cancel", theme::dim_style())),
    ];

    let label_popup = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme::ACCENT2))
                .style(Style::default().bg(theme::SURFACE))
                .title(Span::styled(
                    " 🏷 Add Label ",
                    Style::default().fg(theme::ACCENT2).add_modifier(Modifier::BOLD),
                )),
        );

    f.render_widget(label_popup, popup_area);
}

// ─── Helpers ───────────────────────────────────────────────
fn make_block(title: &str) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded)
        .border_style(theme::border_style())
        .title(Span::styled(
            title,
            theme::title_style(),
        ))
        .padding(Padding::new(0, 0, 0, 0))
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn format_age(dt: chrono::DateTime<chrono::Utc>) -> String {
    let dur = Utc::now() - dt;
    let days = dur.num_days();
    if days > 0 {
        format!("{}d", days)
    } else {
        let hours = dur.num_hours();
        if hours > 0 {
            format!("{}h", hours)
        } else {
            format!("{}m", dur.num_minutes().max(1))
        }
    }
}
