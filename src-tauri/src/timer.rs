use rusqlite::{params, Connection, OptionalExtension, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionState {
    Running,
    Paused,
    Break,
    FocusFinished,
    BreakFinished,
    Completed,
}

impl SessionState {
    pub fn as_str(&self) -> &'static str {
        match self {
            SessionState::Running => "running",
            SessionState::Paused => "paused",
            SessionState::Break => "break",
            SessionState::FocusFinished => "focus_finished",
            SessionState::BreakFinished => "break_finished",
            SessionState::Completed => "completed",
        }
    }
    pub fn from_str(s: &str) -> Self {
        match s {
            "running" => SessionState::Running,
            "paused" => SessionState::Paused,
            "break" => SessionState::Break,
            "focus_finished" => SessionState::FocusFinished,
            "break_finished" => SessionState::BreakFinished,
            _ => SessionState::Completed,
        }
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct CachedTimer {
    pub id: String,
    pub name: String,
    pub status: String,
    pub focus_extension: i64,
    pub break_extension: i64, // NEW
    pub work_duration: i64,   // per-session focus length (seconds)
    pub total_focus: i64,
    pub total_break: i64,
    pub phase_focus: i64,
    pub phase_break: i64,
    pub current_start: Option<i64>,
    pub current_type: String,
}

pub fn get_cache_state(conn: &Connection) -> Result<Option<CachedTimer>> {
    let session_res = conn.query_row(
        "SELECT id, name, status, focus_extension, break_extension, work_duration FROM sessions WHERE status NOT IN ('completed') ORDER BY created_at DESC LIMIT 1",
        [],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?, row.get::<_, i64>(3)?, row.get::<_, i64>(4)?, row.get::<_, i64>(5)?))
    );

    let (id, name, status, focus_extension, break_extension, work_duration) = match session_res {
        Ok(s) => s,
        Err(_) => return Ok(None),
    };

    let mut stmt = conn.prepare("SELECT start_time, end_time, interval_type FROM session_intervals WHERE session_id = ?1 ORDER BY start_time ASC")?;

    let mut total_focus = 0;
    let mut total_break = 0;
    let mut phase_focus = 0;
    let mut phase_break = 0;
    let mut current_start = None;
    let mut current_type = "focus".to_string();
    let mut last_type = "".to_string();

    let rows = stmt.query_map(params![id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, Option<i64>>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;

    for row in rows.flatten() {
        let (start, end, i_type) = row;
        let duration = if let Some(e) = end {
            e - start
        } else {
            current_start = Some(start);
            current_type = i_type.clone();
            0
        };

        if i_type == "focus" {
            total_focus += duration;
            if last_type != "focus" {
                phase_focus = 0;
            }
            phase_focus += duration;
        } else if i_type == "break" {
            total_break += duration;
            if last_type != "break" {
                phase_break = 0;
            }
            phase_break += duration;
        }
        last_type = i_type;
    }

    if current_start.is_none() && !last_type.is_empty() {
        current_type = last_type;
    }

    Ok(Some(CachedTimer {
        id,
        name,
        status,
        focus_extension,
        break_extension,
        work_duration,
        total_focus,
        total_break,
        phase_focus,
        phase_break,
        current_start,
        current_type,
    }))
}

pub fn get_latest_session(conn: &Connection) -> Result<Option<(String, String, String)>> {
    conn.query_row(
        "SELECT status, name, tag FROM sessions ORDER BY created_at DESC LIMIT 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .optional()
}

pub fn start_new(conn: &Connection, name: &str, tag: &str, work_seconds: i64) -> Result<()> {
    let _ = stop_active(conn);
    let session_id = uuid::Uuid::now_v7().to_string();
    conn.execute("INSERT INTO sessions (id, name, tag, status, created_at, focus_extension, break_extension, work_duration) VALUES (?1, ?2, ?3, ?4, CAST(strftime('%s', 'now') AS INTEGER), 0, 0, ?5)", params![session_id, name, tag, SessionState::Running.as_str(), work_seconds])?;
    conn.execute("INSERT INTO session_intervals (session_id, start_time, interval_type) VALUES (?1, CAST(strftime('%s', 'now') AS INTEGER), 'focus')", params![session_id])?;
    Ok(())
}

pub fn stop_active(conn: &Connection) -> Result<()> {
    if let Ok(session_id) = conn.query_row("SELECT id FROM sessions WHERE status NOT IN ('completed') ORDER BY created_at DESC LIMIT 1", [], |row| row.get::<_, String>(0)) {
        conn.execute("UPDATE session_intervals SET end_time = CAST(strftime('%s', 'now') AS INTEGER) WHERE session_id = ?1 AND end_time IS NULL", params![session_id])?;
        conn.execute("UPDATE sessions SET status = ?2, completed_at = CAST(strftime('%s', 'now') AS INTEGER) WHERE id = ?1", params![session_id, SessionState::Completed.as_str()])?;
    }
    Ok(())
}

pub fn toggle_active(conn: &Connection) -> Result<()> {
    if let Ok((session_id, status_str)) = conn.query_row("SELECT id, status FROM sessions WHERE status NOT IN ('completed') ORDER BY created_at DESC LIMIT 1", [], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))) {
        let state = SessionState::from_str(&status_str);
        match state {
            SessionState::Running | SessionState::Break => { let _ = pause_active(conn); }
            SessionState::Paused => {
                let last_type: String = conn.query_row("SELECT interval_type FROM session_intervals WHERE session_id = ?1 ORDER BY id DESC LIMIT 1", params![session_id], |row| row.get(0)).unwrap_or_else(|_| "focus".to_string());
                let next_status = if last_type == "break" { SessionState::Break } else { SessionState::Running };
                conn.execute("UPDATE sessions SET status = ?2 WHERE id = ?1", params![session_id, next_status.as_str()])?;
                conn.execute("INSERT INTO session_intervals (session_id, start_time, interval_type) VALUES (?1, CAST(strftime('%s', 'now') AS INTEGER), ?2)", params![session_id, last_type])?;
            }
            SessionState::FocusFinished => { let _ = start_break_interval(conn); }
            SessionState::BreakFinished => {
                // Resets break extensions to 0 when diving back into active focus
                conn.execute("UPDATE sessions SET status = ?2, focus_extension = 0, break_extension = 0 WHERE id = ?1", params![session_id, SessionState::Running.as_str()])?;
                conn.execute("INSERT INTO session_intervals (session_id, start_time, interval_type) VALUES (?1, CAST(strftime('%s', 'now') AS INTEGER), 'focus')", params![session_id])?;
            }
            SessionState::Completed => {}
        }
    }
    Ok(())
}

pub fn delay_focus(conn: &Connection, seconds: i64) -> Result<()> {
    if let Ok(session_id) = conn.query_row(
        "SELECT id FROM sessions WHERE status = 'focus_finished' ORDER BY created_at DESC LIMIT 1",
        [],
        |row| row.get::<_, String>(0),
    ) {
        conn.execute(
            "UPDATE sessions SET status = 'running', focus_extension = focus_extension + ?2 WHERE id = ?1",
            params![session_id, seconds]
        )?;
        conn.execute("INSERT INTO session_intervals (session_id, start_time, interval_type) VALUES (?1, CAST(strftime('%s', 'now') AS INTEGER), 'focus')", params![session_id])?;
    }
    Ok(())
}

pub fn delay_break(conn: &Connection, seconds: i64) -> Result<()> {
    if let Ok(session_id) = conn.query_row(
        "SELECT id FROM sessions WHERE status = 'break_finished' ORDER BY created_at DESC LIMIT 1",
        [],
        |row| row.get::<_, String>(0),
    ) {
        conn.execute(
            "UPDATE sessions SET status = 'break', break_extension = break_extension + ?2 WHERE id = ?1",
            params![session_id, seconds]
        )?;
        conn.execute("INSERT INTO session_intervals (session_id, start_time, interval_type) VALUES (?1, CAST(strftime('%s', 'now') AS INTEGER), 'break')", params![session_id])?;
    }
    Ok(())
}

pub fn finish_focus(conn: &Connection) -> Result<()> {
    if let Ok(session_id) = conn.query_row(
        "SELECT id FROM sessions WHERE status = 'running' ORDER BY created_at DESC LIMIT 1",
        [],
        |row| row.get::<_, String>(0),
    ) {
        conn.execute("UPDATE session_intervals SET end_time = CAST(strftime('%s', 'now') AS INTEGER) WHERE session_id = ?1 AND end_time IS NULL", params![session_id])?;
        conn.execute(
            "UPDATE sessions SET status = 'focus_finished' WHERE id = ?1",
            params![session_id],
        )?;
    }
    Ok(())
}

pub fn finish_break(conn: &Connection) -> Result<()> {
    if let Ok(session_id) = conn.query_row(
        "SELECT id FROM sessions WHERE status = 'break' ORDER BY created_at DESC LIMIT 1",
        [],
        |row| row.get::<_, String>(0),
    ) {
        conn.execute("UPDATE session_intervals SET end_time = CAST(strftime('%s', 'now') AS INTEGER) WHERE session_id = ?1 AND end_time IS NULL", params![session_id])?;
        conn.execute(
            "UPDATE sessions SET status = 'break_finished' WHERE id = ?1",
            params![session_id],
        )?;
    }
    Ok(())
}

pub fn start_break_interval(conn: &Connection) -> Result<()> {
    if let Ok(session_id) = conn.query_row("SELECT id FROM sessions WHERE status NOT IN ('completed') ORDER BY created_at DESC LIMIT 1", [], |row| row.get::<_, String>(0)) {
        conn.execute("UPDATE session_intervals SET end_time = CAST(strftime('%s', 'now') AS INTEGER) WHERE session_id = ?1 AND end_time IS NULL", params![session_id])?;
        conn.execute("UPDATE sessions SET status = 'break', focus_extension = 0 WHERE id = ?1", params![session_id])?;
        conn.execute("INSERT INTO session_intervals (session_id, start_time, interval_type) VALUES (?1, CAST(strftime('%s', 'now') AS INTEGER), 'break')", params![session_id])?;
    }
    Ok(())
}

pub fn pause_active(conn: &Connection) -> Result<()> {
    if let Ok(session_id) = conn.query_row("SELECT id FROM sessions WHERE status IN ('running', 'break') ORDER BY created_at DESC LIMIT 1", [], |row| row.get::<_, String>(0)) {
        conn.execute("UPDATE session_intervals SET end_time = CAST(strftime('%s', 'now') AS INTEGER) WHERE session_id = ?1 AND end_time IS NULL", params![session_id])?;
        conn.execute("UPDATE sessions SET status = 'paused' WHERE id = ?1", params![session_id])?;
    }
    Ok(())
}

pub const DEFAULT_WORK_DURATION: i64 = 25 * 60;
pub const DEFAULT_BREAK_DURATION: i64 = 5 * 60;
pub const DEFAULT_FOCUS_EXTENSION_DURATION: i64 = 5 * 60;
pub const DEFAULT_BREAK_EXTENSION_DURATION: i64 = 1 * 60; // NEW

pub fn get_phase_focus(timer: &CachedTimer) -> i64 {
    let mut total = timer.phase_focus;
    if timer.status == "running" && timer.current_type == "focus" {
        if let Some(start) = timer.current_start {
            total += std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64
                - start;
        }
    }
    total
}

pub fn get_phase_break(timer: &CachedTimer) -> i64 {
    let mut total = timer.phase_break;
    if timer.status == "break" && timer.current_type == "break" {
        if let Some(start) = timer.current_start {
            total += std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64
                - start;
        }
    }
    total
}

pub fn get_total_focus(timer: &CachedTimer) -> i64 {
    let mut total = timer.total_focus;
    if timer.status == "running" && timer.current_type == "focus" {
        if let Some(start) = timer.current_start {
            total += std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64
                - start;
        }
    }
    total
}

pub fn get_total_break(timer: &CachedTimer) -> i64 {
    let mut total = timer.total_break;
    if timer.status == "break" && timer.current_type == "break" {
        if let Some(start) = timer.current_start {
            total += std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64
                - start;
        }
    }
    total
}
#[derive(serde::Serialize)]
pub struct TodayTask {
    pub id: String,
    pub name: String,
    pub tag: String,
    pub status: String,
    pub total_focus: i64,
}

#[derive(serde::Serialize)]
pub struct TodayStats {
    pub focus_time: i64,
    pub break_time: i64,
    pub tasks: Vec<TodayTask>,
}

pub fn get_today_stats(conn: &Connection) -> Result<TodayStats> {
    // 1. Sum up total focus and break times for today
    let mut stats_stmt = conn.prepare("
        SELECT interval_type, SUM(IFNULL(end_time, CAST(strftime('%s', 'now') AS INTEGER)) - start_time)
        FROM session_intervals
        WHERE date(start_time, 'unixepoch', 'localtime') = date('now', 'localtime')
        GROUP BY interval_type
    ")?;

    let mut focus_time = 0;
    let mut break_time = 0;

    let stats_iter = stats_stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;

    for stat in stats_iter.flatten() {
        if stat.0 == "focus" {
            focus_time += stat.1;
        } else if stat.0 == "break" {
            break_time += stat.1;
        }
    }

    // 2. Fetch all individual tasks created today with their specific focus durations
    let mut tasks_stmt = conn.prepare("
        SELECT s.id, s.name, s.tag, s.status,
               SUM(IFNULL(i.end_time, CAST(strftime('%s', 'now') AS INTEGER)) - i.start_time) as duration
        FROM sessions s
        LEFT JOIN session_intervals i ON s.id = i.session_id AND i.interval_type = 'focus'
        WHERE date(s.created_at, 'unixepoch', 'localtime') = date('now', 'localtime')
        GROUP BY s.id
        ORDER BY s.created_at DESC
    ")?;

    let tasks_iter = tasks_stmt.query_map([], |row| {
        Ok(TodayTask {
            id: row.get(0)?,
            name: row.get(1)?,
            tag: row.get(2)?,
            status: row.get(3)?,
            total_focus: row.get(4).unwrap_or(0),
        })
    })?;

    let tasks: Vec<TodayTask> = tasks_iter.flatten().collect();

    Ok(TodayStats {
        focus_time,
        break_time,
        tasks,
    })
}
