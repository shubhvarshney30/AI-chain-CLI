use crate::db::Database;
use crate::models::{Issue, Milestone, Session};
use anyhow::Result;

// ─── Enums ─────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Dashboard,
    Issues,
    Milestones,
    SessionTab,
}

impl ActiveTab {
    pub fn index(&self) -> usize {
        match self {
            Self::Dashboard => 0,
            Self::Issues => 1,
            Self::Milestones => 2,
            Self::SessionTab => 3,
        }
    }

    pub fn from_index(i: usize) -> Self {
        match i % 4 {
            0 => Self::Dashboard,
            1 => Self::Issues,
            2 => Self::Milestones,
            3 => Self::SessionTab,
            _ => Self::Dashboard,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Dashboard => " Dashboard ",
            Self::Issues => " Issues ",
            Self::Milestones => " Milestones ",
            Self::SessionTab => " Session ",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Search,
    CreateTitle,
    CreateDesc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Popup {
    None,
    Help,
    CreateIssue,
    ConfirmDelete,
    AddLabel,
}

// ─── Priority stats ────────────────────────────────────────
#[derive(Debug, Default)]
pub struct PriorityStats {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
}

// ─── App State ─────────────────────────────────────────────
pub struct App {
    pub running: bool,
    pub active_tab: ActiveTab,
    pub input_mode: InputMode,
    pub popup: Popup,

    // Issue list state
    pub issues: Vec<Issue>,
    pub filtered_issues: Vec<Issue>,
    pub issue_index: usize,
    pub show_detail: bool,
    pub issue_labels: std::collections::HashMap<i64, Vec<String>>,
    pub issue_filter_status: String,

    // Issue detail
    pub detail_comments: Vec<crate::models::Comment>,
    pub detail_subissues: Vec<Issue>,
    pub detail_time: i64,
    pub detail_blockers: Vec<i64>,
    pub detail_related: Vec<Issue>,
    pub detail_scroll: u16,

    // Search
    pub search_query: String,

    // Create issue
    pub create_title: String,
    pub create_desc: String,
    pub create_priority: String,

    // Add label
    pub label_input: String,

    // Session
    pub current_session: Option<Session>,
    pub last_session: Option<Session>,

    // Timer
    pub active_timer: Option<(i64, chrono::DateTime<chrono::Utc>)>,

    // Milestones
    pub milestones: Vec<Milestone>,
    pub milestone_index: usize,
    pub milestone_issues: Vec<Issue>,

    // Dashboard
    pub ready_issues: Vec<Issue>,
    pub priority_stats: PriorityStats,
    pub total_open: usize,
    pub total_closed: usize,

    // Recommendation
    pub next_issue: Option<Issue>,
    pub next_progress: Option<(i32, i32)>,

    // Tick counter (for animations)
    pub tick: u64,
}

impl App {
    pub fn new(db: &Database) -> Result<Self> {
        let mut app = App {
            running: true,
            active_tab: ActiveTab::Dashboard,
            input_mode: InputMode::Normal,
            popup: Popup::None,

            issues: Vec::new(),
            filtered_issues: Vec::new(),
            issue_index: 0,
            show_detail: false,
            issue_labels: std::collections::HashMap::new(),
            issue_filter_status: "open".to_string(),

            detail_comments: Vec::new(),
            detail_subissues: Vec::new(),
            detail_time: 0,
            detail_blockers: Vec::new(),
            detail_related: Vec::new(),
            detail_scroll: 0,

            search_query: String::new(),

            create_title: String::new(),
            create_desc: String::new(),
            create_priority: "medium".to_string(),

            label_input: String::new(),

            current_session: None,
            last_session: None,

            active_timer: None,

            milestones: Vec::new(),
            milestone_index: 0,
            milestone_issues: Vec::new(),

            ready_issues: Vec::new(),
            priority_stats: PriorityStats::default(),
            total_open: 0,
            total_closed: 0,

            next_issue: None,
            next_progress: None,

            tick: 0,
        };
        app.refresh_all(db)?;
        Ok(app)
    }

    /// Reload all data from the database
    pub fn refresh_all(&mut self, db: &Database) -> Result<()> {
        self.refresh_issues(db)?;
        self.refresh_session(db)?;
        self.refresh_milestones(db)?;
        self.refresh_timer(db)?;
        self.refresh_dashboard(db)?;
        Ok(())
    }

    pub fn refresh_issues(&mut self, db: &Database) -> Result<()> {
        let status = if self.issue_filter_status == "all" {
            None
        } else {
            Some(self.issue_filter_status.as_str())
        };
        self.issues = db.list_issues(status, None, None)?;

        // Build labels map
        self.issue_labels.clear();
        for issue in &self.issues {
            let labels = db.get_labels(issue.id)?;
            if !labels.is_empty() {
                self.issue_labels.insert(issue.id, labels);
            }
        }

        self.apply_filter();
        Ok(())
    }

    pub fn apply_filter(&mut self) {
        if self.search_query.is_empty() {
            self.filtered_issues = self.issues.clone();
        } else {
            let q = self.search_query.to_lowercase();
            self.filtered_issues = self
                .issues
                .iter()
                .filter(|i| {
                    i.title.to_lowercase().contains(&q)
                        || i.description
                            .as_ref()
                            .map(|d| d.to_lowercase().contains(&q))
                            .unwrap_or(false)
                        || self
                            .issue_labels
                            .get(&i.id)
                            .map(|labels| labels.iter().any(|l| l.to_lowercase().contains(&q)))
                            .unwrap_or(false)
                })
                .cloned()
                .collect();
        }
        if self.issue_index >= self.filtered_issues.len() && !self.filtered_issues.is_empty() {
            self.issue_index = self.filtered_issues.len() - 1;
        }
    }

    pub fn refresh_detail(&mut self, db: &Database) -> Result<()> {
        if let Some(issue) = self.selected_issue() {
            let id = issue.id;
            self.detail_comments = db.get_comments(id)?;
            self.detail_subissues = db.get_subissues(id)?;
            self.detail_time = db.get_total_time(id)?;
            self.detail_blockers = db.get_blockers(id)?;
            self.detail_related = db.get_related_issues(id)?;
            self.detail_scroll = 0;
        }
        Ok(())
    }

    pub fn refresh_session(&mut self, db: &Database) -> Result<()> {
        self.current_session = db.get_current_session()?;
        self.last_session = db.get_last_session()?;
        Ok(())
    }

    pub fn refresh_timer(&mut self, db: &Database) -> Result<()> {
        self.active_timer = db.get_active_timer()?;
        Ok(())
    }

    pub fn refresh_milestones(&mut self, db: &Database) -> Result<()> {
        self.milestones = db.list_milestones(Some("all"))?;
        if !self.milestones.is_empty() {
            let ms_id = self.milestones[self.milestone_index.min(self.milestones.len() - 1)].id;
            self.milestone_issues = db.get_milestone_issues(ms_id)?;
        }
        Ok(())
    }

    pub fn refresh_dashboard(&mut self, db: &Database) -> Result<()> {
        self.ready_issues = db.list_ready_issues()?;

        let all_open = db.list_issues(Some("open"), None, None)?;
        let all_closed = db.list_issues(Some("closed"), None, None)?;
        self.total_open = all_open.len();
        self.total_closed = all_closed.len();

        // Priority breakdown
        self.priority_stats = PriorityStats::default();
        for issue in &all_open {
            match issue.priority.as_str() {
                "critical" => self.priority_stats.critical += 1,
                "high" => self.priority_stats.high += 1,
                "medium" => self.priority_stats.medium += 1,
                "low" => self.priority_stats.low += 1,
                _ => {}
            }
        }

        // Next recommendation
        self.next_issue = None;
        self.next_progress = None;
        let mut best_score = -1i32;
        for issue in &self.ready_issues {
            if issue.parent_id.is_some() {
                continue;
            }
            let pw = match issue.priority.as_str() {
                "critical" => 400,
                "high" => 300,
                "medium" => 200,
                "low" => 100,
                _ => 0,
            };
            let subs = db.get_subissues(issue.id)?;
            let progress = if subs.is_empty() {
                None
            } else {
                let total = subs.len() as i32;
                let closed = subs.iter().filter(|s| s.status == "closed").count() as i32;
                Some((closed, total))
            };
            let bonus = match &progress {
                Some((c, t)) if *c > 0 && c < t => 50,
                _ => 0,
            };
            let score = pw + bonus;
            if score > best_score {
                best_score = score;
                self.next_issue = Some(issue.clone());
                self.next_progress = progress;
            }
        }

        Ok(())
    }

    pub fn selected_issue(&self) -> Option<&Issue> {
        self.filtered_issues.get(self.issue_index)
    }

    pub fn next_tab(&mut self) {
        self.active_tab = ActiveTab::from_index(self.active_tab.index() + 1);
    }

    pub fn prev_tab(&mut self) {
        let i = self.active_tab.index();
        self.active_tab = ActiveTab::from_index(if i == 0 { 3 } else { i - 1 });
    }
}
