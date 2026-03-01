use crate::db::Database;
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::app::{ActiveTab, App, InputMode, Popup};

/// Handle a key event in the TUI. Returns Ok(true) if a db refresh is needed.
pub fn handle_key(app: &mut App, key: KeyEvent, db: &Database) -> Result<bool> {
    // Global quit on Ctrl+C
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        app.running = false;
        return Ok(false);
    }

    // Handle popup first
    if app.popup != Popup::None {
        return handle_popup_key(app, key, db);
    }

    // Handle based on input mode
    match app.input_mode {
        InputMode::Search => handle_search_key(app, key),
        InputMode::Normal => handle_normal_key(app, key, db),
        _ => Ok(false),
    }
}

fn handle_popup_key(app: &mut App, key: KeyEvent, db: &Database) -> Result<bool> {
    match app.popup {
        Popup::Help => {
            // Any key closes help
            app.popup = Popup::None;
            Ok(false)
        }
        Popup::ConfirmDelete => match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                if let Some(issue) = app.selected_issue() {
                    let id = issue.id;
                    db.delete_issue(id)?;
                    app.popup = Popup::None;
                    app.refresh_all(db)?;
                    return Ok(true);
                }
                app.popup = Popup::None;
                Ok(false)
            }
            _ => {
                app.popup = Popup::None;
                Ok(false)
            }
        },
        Popup::CreateIssue => match app.input_mode {
            InputMode::CreateTitle => match key.code {
                KeyCode::Enter => {
                    if !app.create_title.is_empty() {
                        app.input_mode = InputMode::CreateDesc;
                    }
                    Ok(false)
                }
                KeyCode::Esc => {
                    app.popup = Popup::None;
                    app.input_mode = InputMode::Normal;
                    app.create_title.clear();
                    app.create_desc.clear();
                    Ok(false)
                }
                KeyCode::Char(c) => {
                    app.create_title.push(c);
                    Ok(false)
                }
                KeyCode::Backspace => {
                    app.create_title.pop();
                    Ok(false)
                }
                _ => Ok(false),
            },
            InputMode::CreateDesc => match key.code {
                KeyCode::Enter => {
                    // Submit
                    let desc = if app.create_desc.is_empty() {
                        None
                    } else {
                        Some(app.create_desc.as_str())
                    };
                    db.create_issue(&app.create_title, desc, &app.create_priority)?;
                    app.popup = Popup::None;
                    app.input_mode = InputMode::Normal;
                    app.create_title.clear();
                    app.create_desc.clear();
                    app.create_priority = "medium".to_string();
                    app.refresh_all(db)?;
                    Ok(true)
                }
                KeyCode::Esc => {
                    app.popup = Popup::None;
                    app.input_mode = InputMode::Normal;
                    app.create_title.clear();
                    app.create_desc.clear();
                    Ok(false)
                }
                KeyCode::Tab => {
                    // Cycle priority
                    app.create_priority = match app.create_priority.as_str() {
                        "low" => "medium".to_string(),
                        "medium" => "high".to_string(),
                        "high" => "critical".to_string(),
                        "critical" => "low".to_string(),
                        _ => "medium".to_string(),
                    };
                    Ok(false)
                }
                KeyCode::Char(c) => {
                    app.create_desc.push(c);
                    Ok(false)
                }
                KeyCode::Backspace => {
                    app.create_desc.pop();
                    Ok(false)
                }
                _ => Ok(false),
            },
            _ => {
                app.popup = Popup::None;
                app.input_mode = InputMode::Normal;
                Ok(false)
            }
        },
        Popup::AddLabel => match key.code {
            KeyCode::Enter => {
                if let Some(issue) = app.selected_issue() {
                    let id = issue.id;
                    if !app.label_input.is_empty() {
                        db.add_label(id, &app.label_input)?;
                        app.label_input.clear();
                        app.popup = Popup::None;
                        app.input_mode = InputMode::Normal;
                        app.refresh_all(db)?;
                        return Ok(true);
                    }
                }
                app.popup = Popup::None;
                app.input_mode = InputMode::Normal;
                Ok(false)
            }
            KeyCode::Esc => {
                app.popup = Popup::None;
                app.input_mode = InputMode::Normal;
                app.label_input.clear();
                Ok(false)
            }
            KeyCode::Char(c) => {
                app.label_input.push(c);
                Ok(false)
            }
            KeyCode::Backspace => {
                app.label_input.pop();
                Ok(false)
            }
            _ => Ok(false),
        },
        Popup::None => Ok(false),
    }
}

fn handle_search_key(app: &mut App, key: KeyEvent) -> Result<bool> {
    match key.code {
        KeyCode::Esc => {
            app.input_mode = InputMode::Normal;
            app.search_query.clear();
            app.apply_filter();
            Ok(false)
        }
        KeyCode::Enter => {
            app.input_mode = InputMode::Normal;
            Ok(false)
        }
        KeyCode::Char(c) => {
            app.search_query.push(c);
            app.apply_filter();
            Ok(false)
        }
        KeyCode::Backspace => {
            app.search_query.pop();
            app.apply_filter();
            Ok(false)
        }
        _ => Ok(false),
    }
}

fn handle_normal_key(app: &mut App, key: KeyEvent, db: &Database) -> Result<bool> {
    match key.code {
        // ─── Global ───
        KeyCode::Char('q') => {
            app.running = false;
            Ok(false)
        }
        KeyCode::Char('?') => {
            app.popup = Popup::Help;
            Ok(false)
        }
        KeyCode::Tab => {
            app.next_tab();
            if app.active_tab == ActiveTab::Issues {
                app.show_detail = false;
            }
            Ok(false)
        }
        KeyCode::BackTab => {
            app.prev_tab();
            if app.active_tab == ActiveTab::Issues {
                app.show_detail = false;
            }
            Ok(false)
        }

        // Tab-specific shortcuts
        KeyCode::Char('1') => {
            app.active_tab = ActiveTab::Dashboard;
            Ok(false)
        }
        KeyCode::Char('2') => {
            app.active_tab = ActiveTab::Issues;
            Ok(false)
        }
        KeyCode::Char('3') => {
            app.active_tab = ActiveTab::Milestones;
            Ok(false)
        }
        KeyCode::Char('4') => {
            app.active_tab = ActiveTab::SessionTab;
            Ok(false)
        }

        // ─── Navigation ───
        KeyCode::Char('j') | KeyCode::Down => {
            handle_move_down(app, db)?;
            Ok(false)
        }
        KeyCode::Char('k') | KeyCode::Up => {
            handle_move_up(app, db)?;
            Ok(false)
        }

        // ─── Actions ───
        KeyCode::Enter => handle_enter(app, db),
        KeyCode::Esc => {
            if app.show_detail {
                app.show_detail = false;
            }
            Ok(false)
        }
        KeyCode::Char('/') if app.active_tab == ActiveTab::Issues => {
            app.input_mode = InputMode::Search;
            app.search_query.clear();
            Ok(false)
        }
        KeyCode::Char('n') => {
            app.popup = Popup::CreateIssue;
            app.input_mode = InputMode::CreateTitle;
            app.create_title.clear();
            app.create_desc.clear();
            app.create_priority = "medium".to_string();
            Ok(false)
        }
        KeyCode::Char('c') if app.active_tab == ActiveTab::Issues => {
            if let Some(issue) = app.selected_issue() {
                if issue.status == "open" {
                    let id = issue.id;
                    db.close_issue(id)?;
                    app.refresh_all(db)?;
                    return Ok(true);
                }
            }
            Ok(false)
        }
        KeyCode::Char('r') if app.active_tab == ActiveTab::Issues => {
            if let Some(issue) = app.selected_issue() {
                if issue.status == "closed" {
                    let id = issue.id;
                    db.reopen_issue(id)?;
                    app.refresh_all(db)?;
                    return Ok(true);
                }
            }
            Ok(false)
        }
        KeyCode::Char('d') if app.active_tab == ActiveTab::Issues => {
            if app.selected_issue().is_some() {
                app.popup = Popup::ConfirmDelete;
            }
            Ok(false)
        }
        KeyCode::Char('l') if app.active_tab == ActiveTab::Issues => {
            if app.selected_issue().is_some() {
                app.popup = Popup::AddLabel;
                app.input_mode = InputMode::Normal;
                app.label_input.clear();
            }
            Ok(false)
        }
        KeyCode::Char('t') => {
            // Toggle timer
            if let Some((timer_issue_id, _)) = app.active_timer {
                db.stop_timer(timer_issue_id)?;
            } else if let Some(issue) = app.selected_issue() {
                let id = issue.id;
                db.start_timer(id)?;
            }
            app.refresh_timer(db)?;
            Ok(true)
        }
        KeyCode::Char('s') if app.active_tab == ActiveTab::SessionTab => {
            if app.current_session.is_some() {
                if let Some(session) = &app.current_session {
                    let sid = session.id;
                    db.end_session(sid, None)?;
                }
            } else {
                db.start_session()?;
            }
            app.refresh_session(db)?;
            Ok(true)
        }
        KeyCode::Char('f') if app.active_tab == ActiveTab::Issues => {
            // Cycle filter: open -> closed -> all -> open
            app.issue_filter_status = match app.issue_filter_status.as_str() {
                "open" => "closed".to_string(),
                "closed" => "all".to_string(),
                _ => "open".to_string(),
            };
            app.refresh_issues(db)?;
            Ok(false)
        }
        _ => Ok(false),
    }
}

fn handle_move_down(app: &mut App, db: &Database) -> Result<()> {
    match app.active_tab {
        ActiveTab::Issues | ActiveTab::Dashboard => {
            if app.show_detail {
                app.detail_scroll = app.detail_scroll.saturating_add(1);
            } else if !app.filtered_issues.is_empty() {
                app.issue_index = (app.issue_index + 1).min(app.filtered_issues.len() - 1);
                if app.show_detail {
                    app.refresh_detail(db)?;
                }
            }
        }
        ActiveTab::Milestones => {
            if !app.milestones.is_empty() {
                app.milestone_index = (app.milestone_index + 1).min(app.milestones.len() - 1);
                let ms_id = app.milestones[app.milestone_index].id;
                app.milestone_issues = db.get_milestone_issues(ms_id)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn handle_move_up(app: &mut App, db: &Database) -> Result<()> {
    match app.active_tab {
        ActiveTab::Issues | ActiveTab::Dashboard => {
            if app.show_detail {
                app.detail_scroll = app.detail_scroll.saturating_sub(1);
            } else {
                app.issue_index = app.issue_index.saturating_sub(1);
                if app.show_detail {
                    app.refresh_detail(db)?;
                }
            }
        }
        ActiveTab::Milestones => {
            app.milestone_index = app.milestone_index.saturating_sub(1);
            if !app.milestones.is_empty() {
                let ms_id = app.milestones[app.milestone_index].id;
                app.milestone_issues = db.get_milestone_issues(ms_id)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn handle_enter(app: &mut App, db: &Database) -> Result<bool> {
    match app.active_tab {
        ActiveTab::Issues => {
            if app.show_detail {
                app.show_detail = false;
            } else if app.selected_issue().is_some() {
                app.show_detail = true;
                app.refresh_detail(db)?;
            }
            Ok(false)
        }
        ActiveTab::Dashboard => {
            // Jump to recommended issue
            if let Some(next) = &app.next_issue {
                let next_id = next.id;
                app.active_tab = ActiveTab::Issues;
                if let Some(pos) = app.filtered_issues.iter().position(|i| i.id == next_id) {
                    app.issue_index = pos;
                    app.show_detail = true;
                    app.refresh_detail(db)?;
                }
            }
            Ok(false)
        }
        _ => Ok(false),
    }
}
