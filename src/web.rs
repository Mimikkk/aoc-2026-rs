//! Talking to adventofcode.com: session handling, login prompt, input/puzzle download.

use std::{
    fs,
    io::{BufRead, IsTerminal, Write},
    path::PathBuf,
};

use scraper::{Html, Selector};

use crate::root;

const BASE: &str = "https://adventofcode.com";
const USER_AGENT: &str = "aoc-rust-cli (personal puzzle helper)";

pub enum FetchError {
    Status(u16),
    Other(String),
}

fn fetch(url: &str, session: Option<&str>) -> Result<String, FetchError> {
    let mut req = ureq::get(url).header("User-Agent", USER_AGENT);
    if let Some(s) = session {
        req = req.header("Cookie", format!("session={s}"));
    }
    match req.call() {
        Ok(mut resp) => resp
            .body_mut()
            .read_to_string()
            .map_err(|e| FetchError::Other(e.to_string())),
        Err(ureq::Error::StatusCode(code)) => Err(FetchError::Status(code)),
        Err(e) => Err(FetchError::Other(e.to_string())),
    }
}

// ---------------------------------------------------------------- session

fn session_file() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    base.unwrap_or_else(|| root().to_path_buf())
        .join("aoc")
        .join("session")
}

fn stored_session() -> Option<String> {
    std::env::var("AOC_SESSION")
        .ok()
        .or_else(|| fs::read_to_string(session_file()).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Returns a stored session cookie, prompting the user to log in if there is none.
pub fn session() -> Result<String, String> {
    match stored_session() {
        Some(s) => Ok(s),
        None => login(),
    }
}

/// Logged-in username for a session cookie, or `None` if the cookie is not valid.
fn whoami(session: &str) -> Result<Option<String>, String> {
    let html = match fetch(&format!("{BASE}/2015"), Some(session)) {
        Ok(html) => html,
        Err(FetchError::Status(_)) => return Ok(None),
        Err(FetchError::Other(e)) => return Err(format!("could not reach adventofcode.com: {e}")),
    };
    let doc = Html::parse_document(&html);
    let sel = Selector::parse("div.user").unwrap();
    Ok(doc
        .select(&sel)
        .next()
        .and_then(|el| el.text().next())
        .map(|name| name.trim().to_string()))
}

/// Interactive login: opens the browser, asks for the `session` cookie, validates and stores it.
pub fn login() -> Result<String, String> {
    let login_url = format!("{BASE}/auth/login");
    eprintln!("You need to be logged in to adventofcode.com.");
    eprintln!("  1. Log in at {login_url} (opening it in your browser)");
    eprintln!("  2. Open DevTools (F12) -> Application/Storage -> Cookies -> {BASE}");
    eprintln!("  3. Copy the value of the `session` cookie and paste it below");
    open_browser(&login_url);

    loop {
        let raw = read_secret("session cookie (input hidden, empty to cancel): ")?;
        let cookie = raw.trim().trim_start_matches("session=").to_string();
        if cookie.is_empty() {
            return Err("login cancelled".into());
        }
        match whoami(&cookie)? {
            Some(user) => {
                save_session(&cookie)?;
                eprintln!(
                    "Logged in as {user}. Session saved to {}",
                    session_file().display()
                );
                return Ok(cookie);
            }
            None => eprintln!("That cookie was not accepted by adventofcode.com, try again."),
        }
    }
}

fn read_secret(prompt: &str) -> Result<String, String> {
    if std::io::stdin().is_terminal() {
        rpassword::prompt_password(prompt).map_err(|e| e.to_string())
    } else {
        eprint!("{prompt}");
        std::io::stderr().flush().ok();
        let mut line = String::new();
        std::io::stdin()
            .lock()
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        Ok(line)
    }
}

fn save_session(cookie: &str) -> Result<(), String> {
    let path = session_file();
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&path, cookie).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).ok();
    }
    Ok(())
}

fn open_browser(url: &str) {
    let result = if cfg!(windows) {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .status()
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).status()
    } else {
        std::process::Command::new("xdg-open").arg(url).status()
    };
    if result.is_err() {
        eprintln!("(could not open a browser, visit the URL manually)");
    }
}

/// Fetch an authenticated page; on an invalid/expired session, log in again and retry once.
fn fetch_authed(url: &str, year: u16, day: u8) -> Result<String, String> {
    let mut session = session()?;
    for attempt in 0..2 {
        match fetch(url, Some(&session)) {
            Ok(body) => return Ok(body),
            Err(FetchError::Status(404)) => {
                return Err(format!(
                    "{year} day {day} is not unlocked yet (puzzles unlock at midnight EST / 05:00 UTC)"
                ));
            }
            Err(FetchError::Status(400 | 401 | 500)) if attempt == 0 => {
                eprintln!("Your adventofcode.com session is missing or expired.");
                session = login()?;
            }
            Err(FetchError::Status(code)) => return Err(format!("{url}: HTTP {code}")),
            Err(FetchError::Other(e)) => return Err(format!("{url}: {e}")),
        }
    }
    unreachable!()
}

// ---------------------------------------------------------------- downloads

pub fn input_path(year: u16, day: u8) -> PathBuf {
    root().join(format!("inputs/{year}/day{day:02}.txt"))
}

/// Cached puzzle input; downloaded (logging in if needed) when missing.
pub fn input(year: u16, day: u8) -> Result<String, String> {
    let path = input_path(year, day);
    if let Ok(s) = fs::read_to_string(&path) {
        return Ok(s);
    }
    let body = fetch_authed(&format!("{BASE}/{year}/day/{day}/input"), year, day)?;
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&path, &body).map_err(|e| e.to_string())?;
    Ok(body)
}

/// Puzzle page HTML, fetched with the session so part 2 is included once unlocked.
pub fn puzzle_html(year: u16, day: u8) -> Result<String, String> {
    fetch_authed(&format!("{BASE}/{year}/day/{day}"), year, day)
}

pub fn puzzle_url(year: u16, day: u8) -> String {
    format!("{BASE}/{year}/day/{day}")
}
