use ab_glyph::{Font, FontArc, PxScale, ScaleFont, point};
use image::{Rgb, RgbImage};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use time::{OffsetDateTime, macros::format_description};
use uuid::Uuid;

const STAGES: [&str; 8] = [
    "Ingestion",
    "Evidence",
    "Storyboard",
    "Review",
    "Narration",
    "Rendering",
    "Composition",
    "QA",
];
const LIMIT: usize = 10 * 1024 * 1024;
const MAX_PROCESS_OUTPUT: usize = 32 * 1024 * 1024;
const MAX_EXTRACTED_TEXT: usize = 8 * 1024 * 1024;
const MAX_EXTRACTED_PAGES: usize = 500;
const MAX_ACTIVE_JOBS: usize = 2;
const MAX_STORED_JOBS: usize = 100;
const MAX_HTTP_HEADER_BYTES: usize = 16 * 1024;
const MAX_HTTP_HEADERS: usize = 64;
const MAX_HTTP_WORKERS: usize = 8;
const MAX_HTTP_QUEUED_CONNECTIONS: usize = 16;
const HTTP_REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const HTTP_READ_POLL: Duration = Duration::from_millis(250);
const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const FPS: u32 = 24;
const PAGE: &str = include_str!("../web/index.html");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Method {
    Get,
    Post,
}

#[derive(Debug)]
struct Header {
    field: String,
    value: String,
}

impl Header {
    fn from_bytes(name: &[u8], value: &[u8]) -> Result<Self, ()> {
        if !name.iter().copied().all(is_http_token)
            || value
                .iter()
                .any(|b| *b < 0x20 && *b != b'\t' || *b == 0x7f || !b.is_ascii())
        {
            return Err(());
        }
        Ok(Self {
            field: String::from_utf8(name.to_vec()).map_err(|_| ())?,
            value: String::from_utf8(value.to_vec()).map_err(|_| ())?,
        })
    }
}

struct StatusCode(u16);

struct Response {
    status: StatusCode,
    body: Vec<u8>,
    headers: Vec<Header>,
}

impl Response {
    fn from_data(body: impl Into<Vec<u8>>) -> Self {
        Self {
            status: StatusCode(200),
            body: body.into(),
            headers: Vec::new(),
        }
    }

    fn with_status_code(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    fn with_header(mut self, header: Header) -> Self {
        self.headers.push(header);
        self
    }

    fn add_header(&mut self, header: Header) {
        self.headers.push(header);
    }
}

#[derive(Debug)]
struct Request {
    method: Method,
    url: String,
    headers: Vec<Header>,
    body: Cursor<Vec<u8>>,
    body_length: Option<usize>,
    stream: TcpStream,
}

#[derive(Debug)]
struct ParsedHeaders {
    method: Method,
    url: String,
    headers: Vec<Header>,
    body_length: usize,
}

impl Request {
    fn method(&self) -> &Method {
        &self.method
    }
    fn url(&self) -> &str {
        &self.url
    }
    fn headers(&self) -> &[Header] {
        &self.headers
    }
    fn body_length(&self) -> Option<usize> {
        self.body_length
    }
    fn as_reader(&mut self) -> &mut Cursor<Vec<u8>> {
        &mut self.body
    }

    fn respond(mut self, response: Response) -> std::io::Result<()> {
        let reason = match response.status.0 {
            200 => "OK",
            201 => "Created",
            202 => "Accepted",
            206 => "Partial Content",
            400 => "Bad Request",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            409 => "Conflict",
            413 => "Payload Too Large",
            408 => "Request Timeout",
            416 => "Range Not Satisfiable",
            431 => "Request Header Fields Too Large",
            500 => "Internal Server Error",
            _ => "Error",
        };
        write!(self.stream, "HTTP/1.1 {} {}\r\n", response.status.0, reason)?;
        for header in response.headers {
            write!(self.stream, "{}: {}\r\n", header.field, header.value)?;
        }
        write!(
            self.stream,
            "Content-Length: {}\r\nConnection: close\r\n\r\n",
            response.body.len()
        )?;
        self.stream.write_all(&response.body)?;
        self.stream.flush()
    }
}

fn is_http_token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)
}

#[derive(Clone, Serialize, Deserialize)]
struct Event {
    time: String,
    stage: String,
    state: String,
    message: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Scene {
    id: String,
    claim_id: String,
    text: String,
    page: usize,
}

#[derive(Clone, Serialize, Deserialize)]
struct Job {
    id: String,
    name: String,
    source: String,
    status: String,
    stages: HashMap<String, String>,
    events: Vec<Event>,
    scenes: Vec<Scene>,
}

#[derive(Clone)]
struct AppState {
    root: PathBuf,
    token: String,
    port: u16,
    jobs: Arc<Mutex<HashMap<String, Job>>>,
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn job_dir(state: &AppState, id: &str) -> PathBuf {
    state.root.join(id)
}

fn stored_job_count(root: &Path) -> Result<usize, String> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(format!("Could not inspect local job storage: {error}")),
    };
    let mut count = 0;
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("Could not inspect local job storage: {error}"))?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.len() == 32
            && name.bytes().all(|byte| byte.is_ascii_hexdigit())
            && entry
                .file_type()
                .map_err(|error| format!("Could not inspect local job storage: {error}"))?
                .is_dir()
        {
            count += 1;
        }
    }
    Ok(count)
}

fn ensure_job_capacity(active_jobs: usize, stored_jobs: usize) -> Result<(), String> {
    if stored_jobs >= MAX_STORED_JOBS {
        return Err(format!(
            "Local job storage limit reached ({MAX_STORED_JOBS} jobs). Remove old job folders before uploading more."
        ));
    }
    if active_jobs >= MAX_ACTIVE_JOBS {
        return Err(format!(
            "Local processing limit reached ({MAX_ACTIVE_JOBS} concurrent jobs). Wait for an active job to finish."
        ));
    }
    Ok(())
}

fn save_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let tmp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    fs::rename(tmp, path).map_err(|e| e.to_string())
}

fn save_job(state: &AppState, job: &Job) -> Result<(), String> {
    save_json(&job_dir(state, &job.id).join("state.json"), job)
}

fn event(state: &AppState, id: &str, stage: Option<&str>, status: &str, message: &str) {
    let mut jobs = state.jobs.lock().unwrap();
    if let Some(job) = jobs.get_mut(id) {
        if let Some(stage) = stage {
            job.stages.insert(stage.to_owned(), status.to_owned());
        }
        job.events.push(Event {
            time: local_clock(),
            stage: stage.unwrap_or("System").to_owned(),
            state: status.to_owned(),
            message: message.to_owned(),
        });
        let _ = save_job(state, job);
    }
}

fn local_clock() -> String {
    OffsetDateTime::now_local()
        .unwrap_or_else(|_| OffsetDateTime::now_utc())
        .format(&format_description!("[hour]:[minute]:[second]"))
        .unwrap_or_else(|_| "??:??:??".to_string())
}

fn set_job_status(state: &AppState, id: &str, status: &str) {
    if let Some(job) = state.jobs.lock().unwrap().get_mut(id) {
        job.status = status.to_owned();
        let _ = save_job(state, job);
    }
}

fn fail(state: &AppState, id: &str, stage: &str, error: &str) {
    let mut jobs = state.jobs.lock().unwrap();
    if let Some(job) = jobs.get_mut(id) {
        job.status = "failed".into();
        job.stages.insert(stage.to_owned(), "failed".into());
        job.events.push(Event {
            time: local_clock(),
            stage: stage.to_owned(),
            state: "failed".into(),
            message: error.chars().take(1200).collect(),
        });
        let _ = save_job(state, job);
    }
}

fn read_limited(reader: impl Read, limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    reader
        .take(limit.saturating_add(1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Could not read subprocess output: {error}"))?;
    if bytes.len() > limit {
        return Err(format!(
            "Subprocess output exceeded the {limit}-byte limit."
        ));
    }
    Ok(bytes)
}

fn store_process_output(
    stream: &str,
    result: Result<Vec<u8>, String>,
    stdout: &mut Option<Vec<u8>>,
    stderr: &mut Option<Vec<u8>>,
) -> Result<(), String> {
    let bytes = result?;
    match stream {
        "stdout" => *stdout = Some(bytes),
        "stderr" => *stderr = Some(bytes),
        _ => return Err("Unknown subprocess output stream.".into()),
    }
    Ok(())
}

fn run_with_output_limit(
    args: &[String],
    directory: &Path,
    timeout: Duration,
    output_limit: usize,
) -> Result<Vec<u8>, String> {
    if args.is_empty() {
        return Err("Empty subprocess command".into());
    }
    let mut child = Command::new(&args[0])
        .args(&args[1..])
        .current_dir(directory)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not start {}: {e}", args[0]))?;
    let stdout = child.stdout.take().ok_or("Subprocess stdout unavailable")?;
    let stderr = child.stderr.take().ok_or("Subprocess stderr unavailable")?;
    let (output_tx, output_rx) = mpsc::channel();
    let stdout_tx = output_tx.clone();
    thread::spawn(move || {
        let _ = stdout_tx.send(("stdout", read_limited(stdout, output_limit)));
    });
    thread::spawn(move || {
        let _ = output_tx.send(("stderr", read_limited(stderr, output_limit)));
    });
    let mut stdout = None;
    let mut stderr = None;
    let start = Instant::now();
    loop {
        while let Ok((stream, result)) = output_rx.try_recv() {
            if let Err(error) = store_process_output(stream, result, &mut stdout, &mut stderr) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{}: {error}", args[0]));
            }
        }
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            while stdout.is_none() || stderr.is_none() {
                let (stream, result) = output_rx
                    .recv()
                    .map_err(|_| "Subprocess output reader stopped unexpectedly")?;
                store_process_output(stream, result, &mut stdout, &mut stderr)?;
            }
            if !status.success() {
                return Err(format!(
                    "{} exited {}: {}",
                    Path::new(&args[0])
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy(),
                    status,
                    String::from_utf8_lossy(stderr.as_deref().unwrap_or_default())
                        .chars()
                        .rev()
                        .take(1000)
                        .collect::<String>()
                        .chars()
                        .rev()
                        .collect::<String>()
                ));
            }
            return Ok(stdout.unwrap_or_default());
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{} timed out", args[0]));
        }
        thread::sleep(Duration::from_millis(25));
    }
}

fn run(args: &[String], directory: &Path, timeout: Duration) -> Result<Vec<u8>, String> {
    run_with_output_limit(args, directory, timeout, MAX_PROCESS_OUTPUT)
}

fn split_pdf_pages(text: &str) -> Result<Vec<String>, String> {
    // Poppler ends page-oriented output with one form feed. Remove just that
    // separator so a 500-page PDF remains valid; retain any preceding excess
    // separators so page bombs are rejected rather than trimmed away.
    let text = text.strip_suffix('\u{c}').unwrap_or(text);
    let pages: Vec<String> = text
        .split('\u{c}')
        .take(MAX_EXTRACTED_PAGES + 1)
        .map(str::to_owned)
        .collect();
    if pages.len() > MAX_EXTRACTED_PAGES {
        return Err(format!(
            "PDF extraction exceeded the {MAX_EXTRACTED_PAGES}-page limit."
        ));
    }
    Ok(pages)
}

fn executable(names: &[&str]) -> Result<String, String> {
    for name in names {
        if Command::new(name)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok()
        {
            return Ok((*name).to_owned());
        }
    }
    Err(format!("Missing executable: {}", names.join(" or ")))
}

fn create_job(state: &AppState, name: &str, data: &[u8]) -> Result<String, String> {
    let filename = Path::new(name)
        .file_name()
        .and_then(|x| x.to_str())
        .unwrap_or("");
    let extension = Path::new(filename)
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !["pdf", "txt", "md"].contains(&extension.as_str()) || data.is_empty() || data.len() > LIMIT
    {
        return Err("Upload a PDF, TXT or Markdown file, at most 10 MiB.".into());
    }
    if extension == "pdf" && !data.starts_with(b"%PDF-") {
        return Err("Invalid PDF header.".into());
    }
    fs::create_dir_all(&state.root).map_err(|e| e.to_string())?;
    let mut jobs = state.jobs.lock().unwrap();
    let active_jobs = jobs
        .values()
        .filter(|job| job.status == "processing")
        .count();
    ensure_job_capacity(active_jobs, stored_job_count(&state.root)?)?;
    let id = Uuid::new_v4().simple().to_string();
    let directory = job_dir(state, &id);
    fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))
            .map_err(|e| e.to_string())?;
    }
    let source = format!("source.{extension}");
    fs::write(directory.join(&source), data).map_err(|e| e.to_string())?;
    let mut stages = HashMap::new();
    for stage in STAGES {
        stages.insert(stage.to_owned(), "queued".into());
    }
    let job = Job {
        id: id.clone(),
        name: filename.chars().take(200).collect(),
        source,
        status: "processing".into(),
        stages,
        events: Vec::new(),
        scenes: Vec::new(),
    };
    jobs.insert(id.clone(), job);
    drop(jobs);
    event(
        state,
        &id,
        None,
        "running",
        "Job created; local deterministic workers dispatched.",
    );
    let worker_state = state.clone();
    let worker_id = id.clone();
    thread::spawn(move || prepare(&worker_state, &worker_id));
    Ok(id)
}

fn prepare(state: &AppState, id: &str) {
    let directory = job_dir(state, id);
    let mut current = "Ingestion";
    let result = (|| -> Result<(), String> {
        event(
            state,
            id,
            Some(current),
            "running",
            "Extracting source text; recording document hash.",
        );
        let job = state
            .jobs
            .lock()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or("Missing job")?;
        let source = directory.join(&job.source);
        let bytes = fs::read(&source).map_err(|e| e.to_string())?;
        let pages: Vec<String> = if source.extension().and_then(|x| x.to_str()) == Some("pdf") {
            let pdftext = executable(&["pdftotext"])?;
            split_pdf_pages(&String::from_utf8_lossy(&run_with_output_limit(
                &[pdftext, "-layout".into(), job.source.clone(), "-".into()],
                &directory,
                Duration::from_secs(30),
                MAX_EXTRACTED_TEXT,
            )?))?
        } else {
            vec![String::from_utf8(bytes.clone()).map_err(|e| format!("Input is not UTF-8: {e}"))?]
        };
        let nonempty: Vec<_> = pages
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.trim().is_empty())
            .collect();
        if nonempty.is_empty() {
            return Err("No extractable text. OCR is not implemented.".into());
        }
        #[derive(Serialize)]
        struct Page<'a> {
            number: usize,
            text: &'a str,
        }
        #[derive(Serialize)]
        struct Document<'a> {
            sha256: String,
            pages: Vec<Page<'a>>,
        }
        save_json(
            &directory.join("document.json"),
            &Document {
                sha256: sha256(&bytes),
                pages: nonempty
                    .iter()
                    .map(|(i, p)| Page {
                        number: i + 1,
                        text: p,
                    })
                    .collect(),
            },
        )?;
        event(
            state,
            id,
            Some(current),
            "done",
            &format!("Extracted {} text page(s).", nonempty.len()),
        );

        current = "Evidence";
        event(
            state,
            id,
            Some(current),
            "running",
            "Selecting source text excerpts with normalized whitespace, not generating claims.",
        );
        let mut claims = Vec::<(usize, String)>::new();
        'pages: for (page_idx, page) in pages.iter().enumerate() {
            for para in page.split("\n\n") {
                let clean = para.split_whitespace().collect::<Vec<_>>().join(" ");
                if clean.len() < 60 {
                    continue;
                }
                for sentence in split_sentences(&clean) {
                    if (60..=250).contains(&sentence.len()) {
                        claims.push((page_idx + 1, sentence));
                        if claims.len() >= 4 {
                            break 'pages;
                        }
                    }
                }
                if claims.len() >= 4 {
                    break 'pages;
                }
            }
        }
        if claims.is_empty() {
            return Err("No usable complete excerpt found. Supply a text-based manuscript with 60-250 character sentences.".into());
        }
        #[derive(Serialize)]
        struct Claim {
            id: String,
            text: String,
            page: usize,
        }
        let records: Vec<Claim> = claims
            .iter()
            .enumerate()
            .map(|(i, (page, text))| Claim {
                id: format!("C{:02}", i + 1),
                text: text.clone(),
                page: *page,
            })
            .collect();
        save_json(&directory.join("claims.json"), &records)?;
        event(
            state,
            id,
            Some(current),
            "done",
            &format!(
                "Selected {} source-linked draft excerpt(s); human review required.",
                records.len()
            ),
        );

        current = "Storyboard";
        event(
            state,
            id,
            Some(current),
            "running",
            "Building source-linked animatic scene plan.",
        );
        let scenes: Vec<Scene> = records
            .iter()
            .enumerate()
            .map(|(i, c)| Scene {
                id: format!("S{:02}", i + 1),
                claim_id: c.id.clone(),
                text: c.text.clone(),
                page: c.page,
            })
            .collect();
        save_json(&directory.join("storyboard.json"), &scenes)?;
        if let Some(job) = state.jobs.lock().unwrap().get_mut(id) {
            job.scenes = scenes.clone();
        }
        event(
            state,
            id,
            Some(current),
            "done",
            &format!("{} text scenes compiled.", scenes.len()),
        );
        set_job_status(state, id, "review");
        event(
            state,
            id,
            Some("Review"),
            "waiting",
            "Review excerpts and their source pages before approving preview rendering.",
        );
        Ok(())
    })();
    if let Err(error) = result {
        fail(state, id, current, &error);
    }
}

fn split_sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, ch) in text.char_indices() {
        if matches!(ch, '.' | '!' | '?')
            && text
                .get(i + ch.len_utf8()..)
                .map(|s| s.starts_with(char::is_whitespace))
                .unwrap_or(true)
        {
            let part = text[start..i + ch.len_utf8()].trim();
            if !part.is_empty() {
                out.push(part.to_owned());
            }
            start = i + ch.len_utf8();
        }
    }
    let tail = text[start..].trim();
    if !tail.is_empty() {
        out.push(tail.to_owned());
    }
    out
}

fn approve(state: &AppState, id: &str) -> Result<(), String> {
    {
        let mut jobs = state.jobs.lock().unwrap();
        let job = jobs.get_mut(id).ok_or("Job not found")?;
        if job.status != "review" {
            return Err("Only a job awaiting review can be approved.".into());
        }
        job.status = "processing".into();
    }
    event(
        state,
        id,
        Some("Review"),
        "done",
        "Operator approved these excerpts for a draft animatic; not scientific release approval.",
    );
    let worker_state = state.clone();
    let worker_id = id.to_owned();
    thread::spawn(move || produce(&worker_state, &worker_id));
    Ok(())
}

fn load_font() -> Result<FontArc, String> {
    let candidates = [
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/Library/Fonts/Arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
    ];
    for candidate in candidates {
        if let Ok(bytes) = fs::read(candidate)
            && let Ok(font) = FontArc::try_from_vec(bytes)
        {
            return Ok(font);
        }
    }
    Err("No supported system font found for scene rendering.".into())
}

fn text_width(font: &FontArc, text: &str, size: f32) -> f32 {
    let scaled = font.as_scaled(PxScale::from(size));
    text.chars()
        .map(|ch| scaled.h_advance(scaled.glyph_id(ch)))
        .sum()
}

fn wrap_to_width(font: &FontArc, text: &str, size: f32, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && text_width(font, &candidate, size) > max_width {
            lines.push(line);
            line = word.to_owned();
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn paint_text(
    image: &mut RgbImage,
    font: &FontArc,
    text: &str,
    x: i32,
    y: i32,
    size: f32,
    color: [u8; 3],
) {
    let scale = PxScale::from(size);
    let scaled = font.as_scaled(scale);
    let line_height = (scaled.height() + 13.0).round() as i32;
    let mut pen_y = y as f32 + scaled.ascent();
    for line in text.lines() {
        let mut pen_x = x as f32;
        for ch in line.chars() {
            let glyph = scaled
                .glyph_id(ch)
                .with_scale_and_position(scale, point(pen_x, pen_y));
            pen_x += scaled.h_advance(glyph.id);
            if let Some(outline) = font.outline_glyph(glyph) {
                let bounds = outline.px_bounds();
                outline.draw(|gx, gy, coverage| {
                    let px = bounds.min.x as i32 + gx as i32;
                    let py = bounds.min.y as i32 + gy as i32;
                    if px >= 0
                        && py >= 0
                        && (px as u32) < image.width()
                        && (py as u32) < image.height()
                    {
                        let old = image.get_pixel(px as u32, py as u32).0;
                        let a = coverage.clamp(0.0, 1.0);
                        image.put_pixel(
                            px as u32,
                            py as u32,
                            Rgb([
                                (old[0] as f32 * (1.0 - a) + color[0] as f32 * a) as u8,
                                (old[1] as f32 * (1.0 - a) + color[1] as f32 * a) as u8,
                                (old[2] as f32 * (1.0 - a) + color[2] as f32 * a) as u8,
                            ]),
                        );
                    }
                });
            }
        }
        pen_y += line_height as f32;
    }
}

fn card(scene: &Scene, index: usize, total: usize, directory: &Path) -> Result<(), String> {
    let font = load_font()?;
    let mut image = RgbImage::from_pixel(WIDTH, HEIGHT, Rgb([16, 32, 48]));
    for y in 0..7 {
        for x in 0..WIDTH {
            image.put_pixel(x, y, Rgb([75, 214, 188]));
        }
    }
    paint_text(
        &mut image,
        &font,
        "PAPER / ANIMATION",
        80,
        65,
        23.0,
        [75, 214, 188],
    );
    paint_text(
        &mut image,
        &font,
        &format!("EXCERPT {:02} / {:02}", index + 1, total),
        80,
        136,
        28.0,
        [155, 178, 198],
    );
    let mut size = 43.0;
    let mut lines = wrap_to_width(&font, &scene.text, size, 1100.0);
    while lines.len() > 6 && size > 24.0 {
        size -= 2.0;
        lines = wrap_to_width(&font, &scene.text, size, 1100.0);
    }
    paint_text(
        &mut image,
        &font,
        &lines.join("\n"),
        80,
        218,
        size,
        [244, 248, 252],
    );
    paint_text(
        &mut image,
        &font,
        &format!(
            "Source page {}  |  {}  |  Draft text animatic",
            scene.page, scene.claim_id
        ),
        80,
        645,
        21.0,
        [155, 178, 198],
    );
    for x in 80u32..1200 {
        for y in 687..691 {
            image.put_pixel(x, y, Rgb([41, 70, 93]));
        }
    }
    let progress_width = 1120 * (index + 1) / total;
    for x in 80u32..80 + progress_width as u32 {
        for y in 687..691 {
            image.put_pixel(x, y, Rgb([75, 214, 188]));
        }
    }
    image
        .save(directory.join(format!("scene{index}.png")))
        .map_err(|e| e.to_string())
}

fn cue_time(seconds: f64, separator: char) -> String {
    let ms = (seconds * 1000.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02}{}{ms:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        separator
    )
}

fn produce(state: &AppState, id: &str) {
    let directory = job_dir(state, id);
    let mut stage = "Narration";
    let result = (|| -> Result<(), String> {
        let job = state
            .jobs
            .lock()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or("Missing job")?;
        if job.scenes.is_empty() {
            return Err("No approved scenes.".into());
        }
        event(
            state,
            id,
            Some(stage),
            "running",
            "Synthesizing local narration for approved excerpts.",
        );
        let voice = executable(&["espeak-ng", "espeak"])?;
        let ffmpeg = executable(&["ffmpeg"])?;
        let probe = executable(&["ffprobe"])?;
        let mut durations = Vec::<f64>::new();
        for (i, scene) in job.scenes.iter().enumerate() {
            let text = format!("scene{i}.txt");
            fs::write(directory.join(&text), &scene.text).map_err(|e| e.to_string())?;
            let args = vec![
                voice.clone(),
                "-s".into(),
                "155".into(),
                "-f".into(),
                text,
                "-w".into(),
                format!("scene{i}.wav"),
            ];
            run(&args, &directory, Duration::from_secs(90))?;
            let output = run(
                &[
                    "ffprobe".into(),
                    "-v".into(),
                    "error".into(),
                    "-show_entries".into(),
                    "format=duration".into(),
                    "-of".into(),
                    "default=noprint_wrappers=1:nokey=1".into(),
                    format!("scene{i}.wav"),
                ],
                &directory,
                Duration::from_secs(20),
            )?;
            let duration = String::from_utf8_lossy(&output)
                .trim()
                .parse::<f64>()
                .map_err(|e| e.to_string())?;
            durations.push(duration);
            event(
                state,
                id,
                Some(stage),
                "running",
                &format!("Narration {}/{} synthesized.", i + 1, job.scenes.len()),
            );
        }
        event(state, id, Some(stage), "done", "Narration audio measured.");
        stage = "Rendering";
        event(
            state,
            id,
            Some(stage),
            "running",
            "Rendering actual animated text previews (not molecular simulations).",
        );
        for (i, scene) in job.scenes.iter().enumerate() {
            card(scene, i, job.scenes.len(), &directory)?;
            let args = vec![
                ffmpeg.clone(),
                "-nostdin".into(),
                "-y".into(),
                "-loglevel".into(),
                "error".into(),
                "-loop".into(),
                "1".into(),
                "-framerate".into(),
                FPS.to_string(),
                "-i".into(),
                format!("scene{i}.png"),
                "-i".into(),
                format!("scene{i}.wav"),
                "-vf".into(),
                "fade=t=in:d=0.35".into(),
                "-t".into(),
                durations[i].to_string(),
                "-c:v".into(),
                "libx264".into(),
                "-preset".into(),
                "ultrafast".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
                "-c:a".into(),
                "aac".into(),
                "-ar".into(),
                "44100".into(),
                "-ac".into(),
                "1".into(),
                format!("scene{i}.mp4"),
            ];
            run(&args, &directory, Duration::from_secs(90))?;
            event(
                state,
                id,
                Some(stage),
                "running",
                &format!("Rendered scene {}/{}.", i + 1, job.scenes.len()),
            );
        }
        event(
            state,
            id,
            Some(stage),
            "done",
            "All draft scene clips rendered.",
        );
        stage = "Composition";
        event(
            state,
            id,
            Some(stage),
            "running",
            "Composing clips and timed caption tracks.",
        );
        let concat = (0..durations.len())
            .map(|i| format!("file 'scene{i}.mp4'\n"))
            .collect::<String>();
        fs::write(directory.join("concat.txt"), concat).map_err(|e| e.to_string())?;
        run(
            &[
                ffmpeg.clone(),
                "-nostdin".into(),
                "-y".into(),
                "-loglevel".into(),
                "error".into(),
                "-f".into(),
                "concat".into(),
                "-safe".into(),
                "1".into(),
                "-i".into(),
                "concat.txt".into(),
                "-c".into(),
                "copy".into(),
                "video.mp4".into(),
            ],
            &directory,
            Duration::from_secs(90),
        )?;
        let mut start = 0.0;
        let mut srt = String::new();
        let mut vtt = String::from("WEBVTT\n\n");
        for (i, (scene, duration)) in job.scenes.iter().zip(&durations).enumerate() {
            let end = start + duration;
            srt.push_str(&format!(
                "{}\n{} --> {}\n{}\n\n",
                i + 1,
                cue_time(start, ','),
                cue_time(end, ','),
                scene.text
            ));
            vtt.push_str(&format!(
                "{} --> {}\n{}\n\n",
                cue_time(start, '.'),
                cue_time(end, '.'),
                scene.text
            ));
            start = end;
        }
        fs::write(directory.join("captions.srt"), srt).map_err(|e| e.to_string())?;
        fs::write(directory.join("captions.vtt"), vtt).map_err(|e| e.to_string())?;
        event(
            state,
            id,
            Some(stage),
            "done",
            "MP4 and caption tracks written.",
        );
        stage = "QA";
        event(
            state,
            id,
            Some(stage),
            "running",
            "Checking actual media streams and full decode.",
        );
        let probe_args = vec![
            probe,
            "-v".into(),
            "error".into(),
            "-show_streams".into(),
            "-show_format".into(),
            "-of".into(),
            "json".into(),
            "video.mp4".into(),
        ];
        let metadata = run(&probe_args, &directory, Duration::from_secs(30))?;
        let info: serde_json::Value =
            serde_json::from_slice(&metadata).map_err(|e| e.to_string())?;
        let video = info["streams"]
            .as_array()
            .and_then(|streams| streams.iter().find(|s| s["codec_type"] == "video"))
            .ok_or("No video stream")?;
        let has_audio = info["streams"]
            .as_array()
            .map(|streams| streams.iter().any(|s| s["codec_type"] == "audio"))
            .unwrap_or(false);
        if video["width"].as_u64() != Some(WIDTH as u64)
            || video["height"].as_u64() != Some(HEIGHT as u64)
            || !has_audio
        {
            return Err("Preview stream check failed.".into());
        }
        run(
            &[
                ffmpeg,
                "-nostdin".into(),
                "-v".into(),
                "error".into(),
                "-i".into(),
                "video.mp4".into(),
                "-f".into(),
                "null".into(),
                "-".into(),
            ],
            &directory,
            Duration::from_secs(90),
        )?;
        let video_bytes = fs::read(directory.join("video.mp4")).map_err(|e| e.to_string())?;
        let qa = serde_json::json!({"decode":"pass","width":WIDTH,"height":HEIGHT,"video_sha256":sha256(&video_bytes),"duration_seconds":info["format"]["duration"].as_str().unwrap_or("0").parse::<f64>().unwrap_or(0.0),"human_scientific_review":"pending","human_audio_review":"pending","scope":"720p excerpt animatic only"});
        save_json(&directory.join("qa.json"), &qa)?;
        set_job_status(state, id, "preview");
        event(
            state,
            id,
            Some(stage),
            "done",
            "Media decode passed. Draft preview available; scientific and playback review still required.",
        );
        Ok(())
    })();
    if let Err(error) = result {
        fail(state, id, stage, &error);
    }
}

fn header(name: &[u8], value: &[u8]) -> Header {
    Header::from_bytes(name, value).unwrap()
}

fn response(status: u16, body: impl Into<Vec<u8>>, content_type: &str) -> Response {
    Response::from_data(body)
        .with_status_code(StatusCode(status))
        .with_header(header(b"Content-Type", content_type.as_bytes()))
        .with_header(header(b"Cache-Control", b"no-store"))
        .with_header(header(b"X-Content-Type-Options", b"nosniff"))
}

fn json_response(status: u16, body: serde_json::Value) -> Response {
    response(
        status,
        serde_json::to_vec(&body).unwrap_or_default(),
        "application/json; charset=utf-8",
    )
}

fn local_host(request: &Request, port: u16) -> bool {
    host_is_local(header_value(request, "Host"), port)
}

fn host_is_local(host: Option<&str>, port: u16) -> bool {
    host.map(|host| host == format!("127.0.0.1:{port}") || host == format!("localhost:{port}"))
        .unwrap_or(false)
}

fn constant_time_equal(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    let max = left.len().max(right.len());
    for i in 0..max {
        difference |=
            (left.get(i).copied().unwrap_or(0) ^ right.get(i).copied().unwrap_or(0)) as usize;
    }
    difference == 0
}

fn header_value<'a>(request: &'a Request, name: &str) -> Option<&'a str> {
    request
        .headers()
        .iter()
        .find(|h| h.field.as_bytes().eq_ignore_ascii_case(name.as_bytes()))
        .map(|h| h.value.as_str())
}

fn decode_percent(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(v) = u8::from_str_radix(&value[i + 1..i + 3], 16)
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn handle(mut request: Request, state: &AppState) {
    if !local_host(&request, state.port) {
        let _ = request.respond(json_response(
            403,
            serde_json::json!({"error":"Local host only."}),
        ));
        return;
    }
    let method = *request.method();
    let path = request.url().split('?').next().unwrap_or("/").to_owned();
    if method == Method::Get && path == "/" {
        let html = PAGE.replace("__TOKEN__", &state.token);
        let mut response = response(200, html.into_bytes(), "text/html; charset=utf-8");
        response.add_header(header(b"Content-Security-Policy", b"default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'"));
        let _ = request.respond(response);
        return;
    }
    if method == Method::Get && path == "/api/jobs" {
        let jobs = state
            .jobs
            .lock()
            .unwrap()
            .values()
            .cloned()
            .collect::<Vec<_>>();
        let _ = request.respond(response(
            200,
            serde_json::to_vec(&jobs).unwrap_or_default(),
            "application/json; charset=utf-8",
        ));
        return;
    }
    if method == Method::Post && path == "/api/jobs" {
        if !constant_time_equal(
            header_value(&request, "X-Paper-Token")
                .unwrap_or("")
                .as_bytes(),
            state.token.as_bytes(),
        ) {
            let _ = request.respond(json_response(
                403,
                serde_json::json!({"error":"Invalid local request token."}),
            ));
            return;
        }
        let length = request.body_length().unwrap_or(0);
        if length == 0 || length > LIMIT {
            let _ = request.respond(json_response(
                400,
                serde_json::json!({"error":"Upload limit is 10 MiB."}),
            ));
            return;
        }
        let name = decode_percent(header_value(&request, "X-Filename").unwrap_or("source.txt"));
        let mut data = Vec::with_capacity(length);
        if request
            .as_reader()
            .take((LIMIT + 1) as u64)
            .read_to_end(&mut data)
            .is_err()
            || data.len() != length
        {
            let _ = request.respond(json_response(
                400,
                serde_json::json!({"error":"Could not read upload body."}),
            ));
            return;
        }
        match create_job(state, &name, &data) {
            Ok(id) => {
                let _ = request.respond(json_response(201, serde_json::json!({"id":id})));
            }
            Err(error) => {
                let _ = request.respond(json_response(400, serde_json::json!({"error":error})));
            }
        }
        return;
    }
    if method == Method::Post && path.starts_with("/api/jobs/") && path.ends_with("/approve") {
        if !constant_time_equal(
            header_value(&request, "X-Paper-Token")
                .unwrap_or("")
                .as_bytes(),
            state.token.as_bytes(),
        ) {
            let _ = request.respond(json_response(
                403,
                serde_json::json!({"error":"Invalid local request token."}),
            ));
            return;
        }
        let id = path
            .trim_start_matches("/api/jobs/")
            .trim_end_matches("/approve")
            .trim_end_matches('/');
        if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            let _ = request.respond(json_response(
                404,
                serde_json::json!({"error":"Not found."}),
            ));
            return;
        }
        match approve(state, id) {
            Ok(()) => {
                let _ = request.respond(json_response(
                    202,
                    serde_json::json!({"status":"processing"}),
                ));
            }
            Err(error) => {
                let _ = request.respond(json_response(400, serde_json::json!({"error":error})));
            }
        }
        return;
    }
    if method == Method::Get {
        let parts: Vec<_> = path.split('/').collect();
        if parts.len() == 5 && parts[1] == "api" && parts[2] == "jobs" && parts[3].len() == 32 {
            let id = parts[3];
            let file_name = parts[4];
            let allowed = [
                "video.mp4",
                "captions.vtt",
                "captions.srt",
                "storyboard.json",
                "claims.json",
                "document.json",
                "qa.json",
            ];
            if allowed.contains(&file_name)
                && let Some(job) = state.jobs.lock().unwrap().get(id).cloned()
            {
                if job.status != "preview"
                    && !["storyboard.json", "claims.json", "document.json"].contains(&file_name)
                {
                    let _ = request.respond(json_response(
                        409,
                        serde_json::json!({"error":"Preview is not complete."}),
                    ));
                    return;
                }
                let path = job_dir(state, id).join(file_name);
                if let Ok(bytes) = fs::read(&path) {
                    if file_name == "video.mp4" {
                        let video = video_response(&request, bytes);
                        let _ = request.respond(video);
                        return;
                    }
                    let content_type = if file_name.ends_with(".vtt") {
                        "text/vtt"
                    } else if file_name.ends_with(".srt") {
                        "text/plain"
                    } else {
                        "application/json"
                    };
                    let _ = request.respond(response(200, bytes, content_type));
                    return;
                }
            }
        }
    }
    let _ = request.respond(json_response(
        404,
        serde_json::json!({"error":"Not found."}),
    ));
}

fn parse_byte_range(range: Option<&str>, size: usize) -> Result<Option<(usize, usize)>, ()> {
    let Some(range) = range else { return Ok(None) };
    if size == 0 {
        return Err(());
    }
    let range = range.strip_prefix("bytes=").ok_or(())?;
    if range.contains(',') {
        return Err(());
    }
    let (first, last) = range.split_once('-').ok_or(())?;
    if last.contains('-') {
        return Err(());
    }
    if first.is_empty() {
        let suffix = last.parse::<usize>().map_err(|_| ())?;
        if suffix == 0 {
            return Err(());
        }
        return Ok(Some((size.saturating_sub(suffix), size)));
    }
    let start = first.parse::<usize>().map_err(|_| ())?;
    let end = if last.is_empty() {
        size
    } else {
        last.parse::<usize>().map_err(|_| ())?.min(size - 1) + 1
    };
    if start >= size || end <= start {
        return Err(());
    }
    Ok(Some((start, end)))
}

fn video_response(request: &Request, data: Vec<u8>) -> Response {
    let size = data.len();
    let selected = parse_byte_range(header_value(request, "Range"), size);
    let (start, end, code) = match selected {
        Ok(None) => (0, size, 200),
        Ok(Some((start, end))) => (start, end, 206),
        Err(()) => (size, size, 416),
    };
    if code == 416 {
        let response = Response::from_data(Vec::new())
            .with_status_code(StatusCode(416))
            .with_header(header(
                b"Content-Range",
                format!("bytes */{size}").as_bytes(),
            ));
        return response;
    }
    let (body, range_header) = if code == 206 {
        (
            data[start..end].to_vec(),
            Some(format!("bytes {}-{}/{size}", start, end - 1)),
        )
    } else {
        (data, None)
    };
    let mut response =
        response(code, body, "video/mp4").with_header(header(b"Accept-Ranges", b"bytes"));
    if let Some(range) = range_header {
        response.add_header(header(b"Content-Range", range.as_bytes()));
    }
    response
}

fn header_terminator(bytes: &[u8]) -> Option<usize> {
    bytes.windows(4).position(|window| window == b"\r\n\r\n")
}

fn parse_header_block(bytes: &[u8]) -> Result<ParsedHeaders, (u16, String)> {
    if bytes.len() > MAX_HTTP_HEADER_BYTES {
        return Err((431, "Request headers exceed the 16 KiB limit.".into()));
    }
    let text =
        std::str::from_utf8(bytes).map_err(|_| (400, "HTTP headers must be ASCII.".into()))?;
    let Some(without_terminator) = text.strip_suffix("\r\n\r\n") else {
        return Err((400, "Malformed HTTP request headers.".into()));
    };
    let lines = without_terminator.split("\r\n").collect::<Vec<_>>();
    if lines.is_empty() {
        return Err((400, "Malformed HTTP request headers.".into()));
    }
    if lines
        .iter()
        .any(|line| line.contains('\r') || line.contains('\n'))
    {
        return Err((400, "HTTP lines must end with CRLF.".into()));
    }
    let request_line = lines[0];
    if request_line.len() > 4096 || !request_line.is_ascii() {
        return Err((400, "Malformed HTTP request line.".into()));
    }
    if request_line
        .bytes()
        .any(|byte| (byte < 0x21 && byte != b' ') || byte == 0x7f)
    {
        return Err((400, "Malformed HTTP request line.".into()));
    }
    let mut parts = request_line.split(' ');
    let method = match parts.next() {
        Some("GET") => Method::Get,
        Some("POST") => Method::Post,
        Some(_) => return Err((405, "Only GET and POST are supported.".into())),
        None => return Err((400, "Malformed HTTP request line.".into())),
    };
    let url = parts.next().unwrap_or_default();
    let version = parts.next().unwrap_or_default();
    if url.is_empty()
        || !url.starts_with('/')
        || parts.next().is_some()
        || !matches!(version, "HTTP/1.0" | "HTTP/1.1")
        || url.bytes().any(|byte| byte <= 0x20 || byte == 0x7f)
    {
        return Err((400, "Malformed HTTP request line.".into()));
    }

    let mut headers = Vec::new();
    let mut content_length = None;
    for line in lines.iter().skip(1) {
        if line
            .as_bytes()
            .first()
            .is_some_and(|byte| *byte == b' ' || *byte == b'\t')
        {
            return Err((
                400,
                "Obsolete folded HTTP headers are not supported.".into(),
            ));
        }
        if headers.len() >= MAX_HTTP_HEADERS {
            return Err((431, "Request contains more than 64 headers.".into()));
        }
        let line = line.as_bytes();
        let Some(colon) = line.iter().position(|byte| *byte == b':') else {
            return Err((400, "Malformed HTTP header.".into()));
        };
        let name = &line[..colon];
        let value = line[colon + 1..]
            .iter()
            .copied()
            .skip_while(|byte| *byte == b' ' || *byte == b'\t')
            .collect::<Vec<_>>();
        let value = value.strip_suffix(b"\r").unwrap_or(&value);
        let header = Header::from_bytes(name, value)
            .map_err(|_| (400, "Malformed or non-ASCII HTTP header.".into()))?;
        if header.field.eq_ignore_ascii_case("transfer-encoding") {
            return Err((400, "Transfer-Encoding is not supported.".into()));
        }
        if header.field.eq_ignore_ascii_case("content-length") {
            if content_length.is_some() {
                return Err((400, "Duplicate Content-Length is not supported.".into()));
            }
            content_length = Some(
                header
                    .value
                    .parse::<usize>()
                    .map_err(|_| (400, "Invalid Content-Length.".into()))?,
            );
        }
        if header.field.eq_ignore_ascii_case("host")
            && headers
                .iter()
                .any(|existing: &Header| existing.field.eq_ignore_ascii_case("host"))
        {
            return Err((400, "Duplicate Host header is not supported.".into()));
        }
        headers.push(header);
    }
    let content_length = content_length.unwrap_or(0);
    if content_length > LIMIT {
        return Err((413, "Request body exceeds the 10 MiB limit.".into()));
    }
    Ok(ParsedHeaders {
        method,
        url: url.to_owned(),
        headers,
        body_length: content_length,
    })
}

#[cfg(test)]
fn read_request_with_timeout(
    stream: &mut TcpStream,
    timeout: Duration,
) -> Result<Request, (u16, String)> {
    read_request_until(stream, Instant::now() + timeout)
}

fn read_request_until(stream: &mut TcpStream, deadline: Instant) -> Result<Request, (u16, String)> {
    let mut bytes = Vec::with_capacity(MAX_HTTP_HEADER_BYTES.min(4096));
    let header_end = loop {
        if Instant::now() >= deadline {
            return Err((408, "Request timed out.".into()));
        }
        if let Some(end) = header_terminator(&bytes) {
            let length = end + 4;
            if length > MAX_HTTP_HEADER_BYTES {
                return Err((431, "Request headers exceed the 16 KiB limit.".into()));
            }
            break length;
        }
        if bytes.len() >= MAX_HTTP_HEADER_BYTES {
            return Err((431, "Request headers exceed the 16 KiB limit.".into()));
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err((408, "Request timed out.".into()));
        }
        stream
            .set_read_timeout(Some(remaining.min(HTTP_READ_POLL)))
            .map_err(|_| (400, "Could not configure request timeout.".into()))?;
        let mut chunk = [0u8; 1024];
        let capacity = (MAX_HTTP_HEADER_BYTES - bytes.len()).min(chunk.len());
        match stream.read(&mut chunk[..capacity]) {
            Ok(0) => {
                return Err((
                    400,
                    "Connection closed before request headers completed.".into(),
                ));
            }
            Ok(read) => bytes.extend_from_slice(&chunk[..read]),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock
                        | std::io::ErrorKind::TimedOut
                        | std::io::ErrorKind::Interrupted
                ) =>
            {
                continue;
            }
            Err(_) => return Err((400, "Could not read request headers.".into())),
        }
    };

    let ParsedHeaders {
        method,
        url,
        headers,
        body_length,
    } = parse_header_block(&bytes[..header_end])?;
    let mut body = bytes[header_end..].to_vec();
    if body.len() > body_length {
        body.truncate(body_length);
    }
    while body.len() < body_length {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err((408, "Request timed out while reading the body.".into()));
        }
        stream
            .set_read_timeout(Some(remaining.min(HTTP_READ_POLL)))
            .map_err(|_| (400, "Could not configure request timeout.".into()))?;
        let mut chunk = [0u8; 8192];
        let capacity = (body_length - body.len()).min(chunk.len());
        match stream.read(&mut chunk[..capacity]) {
            Ok(0) => {
                return Err((
                    400,
                    "Connection closed before request body completed.".into(),
                ));
            }
            Ok(read) => body.extend_from_slice(&chunk[..read]),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock
                        | std::io::ErrorKind::TimedOut
                        | std::io::ErrorKind::Interrupted
                ) =>
            {
                continue;
            }
            Err(_) => return Err((400, "Could not read request body.".into())),
        }
    }
    if Instant::now() > deadline {
        return Err((408, "Request timed out while reading the body.".into()));
    }
    let response_stream = stream
        .try_clone()
        .map_err(|_| (400, "Could not configure response stream.".into()))?;
    Ok(Request {
        method,
        url,
        headers,
        body: Cursor::new(body),
        body_length: Some(body_length),
        stream: response_stream,
    })
}

fn write_error_response(stream: &mut TcpStream, status: u16, message: &str) {
    let (reason, phrase) = match status {
        400 => ("Bad Request", "Bad Request"),
        405 => ("Method Not Allowed", "Method Not Allowed"),
        408 => ("Request Timeout", "Request Timeout"),
        413 => ("Payload Too Large", "Payload Too Large"),
        431 => (
            "Request Header Fields Too Large",
            "Request Header Fields Too Large",
        ),
        _ => ("Bad Request", "Bad Request"),
    };
    let body = format!("{phrase}: {message}\n");
    let _ = write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.flush();
}

fn serve_connection(mut stream: TcpStream, accepted_at: Instant, state: &AppState) {
    let _ = stream.set_write_timeout(Some(HTTP_REQUEST_TIMEOUT));
    let deadline = accepted_at + HTTP_REQUEST_TIMEOUT;
    match read_request_until(&mut stream, deadline) {
        Ok(request) => handle(request, state),
        Err((status, message)) => {
            write_error_response(&mut stream, status, &message);
        }
    }
}

fn serve(mut state: AppState, port: u16) -> Result<(), String> {
    fs::create_dir_all(&state.root).map_err(|e| e.to_string())?;
    let listener = TcpListener::bind(format!("127.0.0.1:{port}")).map_err(|e| e.to_string())?;
    let (sender, receiver) =
        mpsc::sync_channel::<(TcpStream, Instant)>(MAX_HTTP_QUEUED_CONNECTIONS);
    let receiver = Arc::new(Mutex::new(receiver));
    for _ in 0..MAX_HTTP_WORKERS {
        let receiver = Arc::clone(&receiver);
        let state = state.clone();
        thread::spawn(move || {
            loop {
                let connection = receiver.lock().unwrap().recv();
                match connection {
                    Ok((stream, accepted_at)) => serve_connection(stream, accepted_at, &state),
                    Err(_) => break,
                }
            }
        });
    }
    state.port = port;
    println!("Paper Animation: http://127.0.0.1:{port}");
    for stream in listener.incoming() {
        let stream = stream.map_err(|error| error.to_string())?;
        if sender.send((stream, Instant::now())).is_err() {
            return Err("HTTP worker pool stopped.".into());
        }
    }
    Ok(())
}

fn main() {
    let mut port = 8765u16;
    let args: Vec<_> = std::env::args().collect();
    if let Some(i) = args.iter().position(|x| x == "--port") {
        if let Some(value) = args.get(i + 1).and_then(|x| x.parse::<u16>().ok()) {
            port = value;
        } else {
            eprintln!("Invalid --port value");
            std::process::exit(2);
        }
    }
    let root = std::env::var_os("PAPER_ANIMATION_JOBS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".paper_animation/jobs")
        });
    let state = AppState {
        root,
        token: Uuid::new_v4().simple().to_string(),
        port,
        jobs: Arc::new(Mutex::new(HashMap::new())),
    };
    if let Err(error) = serve(state, port) {
        eprintln!("Could not start server: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn temp_root(label: &str) -> PathBuf {
        let p = env::temp_dir().join(format!(
            "paper-animation-{label}-{}",
            Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn state(root: PathBuf) -> AppState {
        AppState {
            root,
            token: "test-token".into(),
            port: 8765,
            jobs: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    #[test]
    fn rejects_invalid_uploads() {
        let root = temp_root("invalid");
        let s = state(root.clone());
        assert!(create_job(&s, "source.exe", b"unsupported").is_err());
        assert!(create_job(&s, "source.pdf", b"not a PDF").is_err());
        assert!(create_job(&s, "empty.txt", b"").is_err());
        assert!(create_job(&s, "large.txt", &vec![b'x'; LIMIT + 1]).is_err());
        assert!(fs::read_dir(&root).unwrap().next().is_none());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn host_and_token_checks_reject_mismatches() {
        assert!(host_is_local(Some("127.0.0.1:8766"), 8766));
        assert!(host_is_local(Some("localhost:8766"), 8766));
        assert!(!host_is_local(Some("127.0.0.1:8765"), 8766));
        assert!(!host_is_local(Some("example.com:8766"), 8766));
        assert!(!host_is_local(None, 8766));
        assert!(constant_time_equal(b"token", b"token"));
        assert!(!constant_time_equal(b"token", b"wrong"));
        let mut padded = b"token".to_vec();
        padded.resize(261, 0);
        assert!(!constant_time_equal(b"token", &padded));
    }

    #[test]
    fn http_request_parser_bounds_headers_and_body_framing() {
        let valid =
            b"POST /api/jobs HTTP/1.1\r\nHost: 127.0.0.1:8765\r\nContent-Length: 10\r\n\r\n";
        let parsed = parse_header_block(valid).unwrap();
        assert_eq!(parsed.method, Method::Post);
        assert_eq!(parsed.url, "/api/jobs");
        assert_eq!(parsed.headers.len(), 2);
        assert_eq!(parsed.body_length, 10);

        let oversized = vec![b'x'; MAX_HTTP_HEADER_BYTES + 1];
        assert_eq!(parse_header_block(&oversized).unwrap_err().0, 431);
        let too_many = format!(
            "GET / HTTP/1.1\r\n{}\r\n",
            (0..=MAX_HTTP_HEADERS)
                .map(|index| format!("X-{index}: a\r\n"))
                .collect::<String>()
        );
        assert_eq!(parse_header_block(too_many.as_bytes()).unwrap_err().0, 431);
        assert_eq!(
            parse_header_block(
                b"POST /api/jobs HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 1\r\n\r\n"
            )
            .unwrap_err()
            .0,
            400
        );
        assert_eq!(
            parse_header_block(b"POST /api/jobs HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n")
                .unwrap_err()
                .0,
            400
        );
        let too_large = format!(
            "POST /api/jobs HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            LIMIT + 1
        );
        assert_eq!(parse_header_block(too_large.as_bytes()).unwrap_err().0, 413);
        assert!(parse_header_block(b"GET / HTTP/1.1\r\nBad Header: x\r\n\r\n").is_err());
        assert!(parse_header_block(b"GET / HTTP/1.1\nHost: localhost\r\n\r\n").is_err());
    }

    #[test]
    fn http_transport_rejects_oversized_and_stalled_headers() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let oversized_server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            read_request_with_timeout(&mut stream, Duration::from_millis(300))
                .unwrap_err()
                .0
        });
        let mut client = TcpStream::connect(address).unwrap();
        client
            .write_all(&vec![b'x'; MAX_HTTP_HEADER_BYTES + 100])
            .unwrap();
        assert_eq!(oversized_server.join().unwrap(), 431);

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let timeout_server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            read_request_with_timeout(&mut stream, Duration::from_millis(100))
                .unwrap_err()
                .0
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(b"GET /partial").unwrap();
        assert_eq!(timeout_server.join().unwrap(), 408);

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let body_timeout_server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            read_request_with_timeout(&mut stream, Duration::from_millis(100))
                .unwrap_err()
                .0
        });
        let mut client = TcpStream::connect(address).unwrap();
        client
            .write_all(b"POST /api/jobs HTTP/1.1\r\nContent-Length: 5\r\n\r\nab")
            .unwrap();
        assert_eq!(body_timeout_server.join().unwrap(), 408);
    }

    #[test]
    fn event_clock_keeps_readable_time_format() {
        let time = local_clock();
        assert_eq!(time.len(), 8);
        assert_eq!(time.matches(':').count(), 2);
    }

    #[test]
    fn subprocess_output_is_bounded() {
        assert_eq!(
            read_limited(std::io::Cursor::new(b"1234"), 4).unwrap(),
            b"1234"
        );
        assert!(
            read_limited(std::io::Cursor::new(b"12345"), 4)
                .unwrap_err()
                .contains("4-byte limit")
        );
        let args = ["dd", "if=/dev/zero", "bs=33554433", "count=1"].map(str::to_owned);
        let error = run(&args, Path::new("."), Duration::from_secs(10)).unwrap_err();
        assert!(error.contains("33554432-byte limit"), "{error}");

        let args = ["dd", "if=/dev/zero", "bs=8388609", "count=1"].map(str::to_owned);
        let error = run_with_output_limit(
            &args,
            Path::new("."),
            Duration::from_secs(10),
            MAX_EXTRACTED_TEXT,
        )
        .unwrap_err();
        assert!(error.contains("8388608-byte limit"), "{error}");
    }

    #[test]
    fn extracted_page_count_is_bounded() {
        let at_limit = std::iter::repeat_n("page\u{c}", MAX_EXTRACTED_PAGES).collect::<String>();
        let pages = split_pdf_pages(&at_limit).unwrap();
        assert_eq!(pages.len(), MAX_EXTRACTED_PAGES);
        assert!(pages.iter().all(|page| page == "page"));

        let separators = "\u{c}".repeat(100_000);
        assert!(
            split_pdf_pages(&separators)
                .unwrap_err()
                .contains("500-page limit")
        );
    }

    #[test]
    fn pdf_poppler_page_limit_accepts_500_and_rejects_501() {
        assert!(executable(&["pdftotext"]).is_ok(), "Poppler is required");
        assert!(executable(&["pdfunite"]).is_ok(), "Poppler is required");
        let root = temp_root("pdf-page-boundary");
        let two_page = root.join("two-page.pdf");
        let one_page = root.join("one-page.pdf");
        let five_hundred_pages = root.join("500-pages.pdf");
        let five_hundred_one_pages = root.join("501-pages.pdf");
        fs::write(
            &two_page,
            include_bytes!("../tests/fixtures/truth_fixture.pdf"),
        )
        .unwrap();
        fs::write(
            &one_page,
            include_bytes!("../tests/fixtures/image_only_fixture.pdf"),
        )
        .unwrap();

        let two_page_path = two_page.to_string_lossy().into_owned();
        let mut combine_500 = vec!["pdfunite".to_owned()];
        combine_500.extend(std::iter::repeat_n(two_page_path.clone(), 250));
        combine_500.push(five_hundred_pages.to_string_lossy().into_owned());
        run(&combine_500, &root, Duration::from_secs(30)).unwrap();

        let extraction = run_with_output_limit(
            &[
                "pdftotext".into(),
                "-layout".into(),
                five_hundred_pages.to_string_lossy().into_owned(),
                "-".into(),
            ],
            &root,
            Duration::from_secs(30),
            MAX_EXTRACTED_TEXT,
        )
        .unwrap();
        let extracted = String::from_utf8(extraction).unwrap();
        assert!(extracted.ends_with('\u{c}'));
        let pages = split_pdf_pages(&extracted).unwrap();
        assert_eq!(pages.len(), MAX_EXTRACTED_PAGES);
        assert!(pages[0].contains("page one"));
        assert!(pages[MAX_EXTRACTED_PAGES - 1].contains("page two"));

        let mut combine_501 = vec!["pdfunite".to_owned()];
        combine_501.push(five_hundred_pages.to_string_lossy().into_owned());
        combine_501.push(one_page.to_string_lossy().into_owned());
        combine_501.push(five_hundred_one_pages.to_string_lossy().into_owned());
        run(&combine_501, &root, Duration::from_secs(30)).unwrap();
        let extraction = run_with_output_limit(
            &[
                "pdftotext".into(),
                "-layout".into(),
                five_hundred_one_pages.to_string_lossy().into_owned(),
                "-".into(),
            ],
            &root,
            Duration::from_secs(30),
            MAX_EXTRACTED_TEXT,
        )
        .unwrap();
        assert!(
            split_pdf_pages(&String::from_utf8(extraction).unwrap())
                .unwrap_err()
                .contains("500-page limit")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn local_job_capacity_is_bounded() {
        assert!(ensure_job_capacity(1, MAX_STORED_JOBS - 1).is_ok());
        assert!(
            ensure_job_capacity(MAX_ACTIVE_JOBS, 0)
                .unwrap_err()
                .contains("concurrent jobs")
        );
        assert!(
            ensure_job_capacity(0, MAX_STORED_JOBS)
                .unwrap_err()
                .contains("storage limit")
        );

        let active_root = temp_root("active-capacity");
        let active_state = state(active_root.clone());
        for index in 0..MAX_ACTIVE_JOBS {
            let id = format!("{index:032x}");
            active_state.jobs.lock().unwrap().insert(
                id.clone(),
                Job {
                    id,
                    name: "active.txt".into(),
                    source: "source.txt".into(),
                    status: "processing".into(),
                    stages: HashMap::new(),
                    events: Vec::new(),
                    scenes: Vec::new(),
                },
            );
        }
        assert!(
            create_job(&active_state, "new.txt", b"valid text")
                .unwrap_err()
                .contains("concurrent jobs")
        );
        assert!(fs::read_dir(&active_root).unwrap().next().is_none());
        let _ = fs::remove_dir_all(active_root);

        let stored_root = temp_root("stored-capacity");
        for index in 0..MAX_STORED_JOBS {
            fs::create_dir(stored_root.join(format!("{index:032x}"))).unwrap();
        }
        let stored_state = state(stored_root.clone());
        assert!(
            create_job(&stored_state, "new.txt", b"valid text")
                .unwrap_err()
                .contains("storage limit")
        );
        assert_eq!(stored_job_count(&stored_root).unwrap(), MAX_STORED_JOBS);
        let _ = fs::remove_dir_all(&stored_root);

        let root = temp_root("job-capacity");
        fs::create_dir(root.join("0123456789abcdef0123456789abcdef")).unwrap();
        fs::create_dir(root.join("not-a-job")).unwrap();
        assert_eq!(stored_job_count(&root).unwrap(), 1);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn byte_ranges_are_bounded_and_single_range_only() {
        assert_eq!(parse_byte_range(None, 10), Ok(None));
        assert_eq!(parse_byte_range(Some("bytes=0-0"), 10), Ok(Some((0, 1))));
        assert_eq!(parse_byte_range(Some("bytes=0-"), 10), Ok(Some((0, 10))));
        assert_eq!(parse_byte_range(Some("bytes=4-99"), 10), Ok(Some((4, 10))));
        assert_eq!(parse_byte_range(Some("bytes=-4"), 10), Ok(Some((6, 10))));
        assert!(parse_byte_range(Some("bytes=-0"), 10).is_err());
        assert!(parse_byte_range(Some("bytes=10-"), 10).is_err());
        assert!(parse_byte_range(Some("bytes=4-3"), 10).is_err());
        assert!(parse_byte_range(Some("bytes=0-1,4-5"), 10).is_err());
        assert!(parse_byte_range(Some("bytes=0-0"), 0).is_err());
    }

    #[test]
    fn unusable_excerpt_fails_explicitly() {
        let root = temp_root("excerpt");
        let s = state(root.clone());
        let id = create_job(&s, "short.txt", b"Too short.").unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while s.jobs.lock().unwrap()[&id].status == "processing" && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        let jobs = s.jobs.lock().unwrap();
        assert_eq!(jobs[&id].status, "failed");
        assert_eq!(jobs[&id].stages["Evidence"], "failed");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn pdf_truth_fixture_preserves_page_locators() {
        assert!(executable(&["pdftotext"]).is_ok(), "Poppler is required");
        let root = temp_root("pdf-truth");
        let s = state(root.clone());
        let bytes = include_bytes!("../tests/fixtures/truth_fixture.pdf");
        let id = create_job(&s, "truth_fixture.pdf", bytes).unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while s.jobs.lock().unwrap()[&id].status == "processing" && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        let job = s.jobs.lock().unwrap()[&id].clone();
        assert_eq!(job.status, "review");
        let document: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join(&id).join("document.json")).unwrap())
                .unwrap();
        assert_eq!(document["sha256"], sha256(bytes));
        let pages = document["pages"].as_array().unwrap();
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0]["number"], 1);
        assert_eq!(pages[1]["number"], 2);
        assert!(pages[0]["text"].as_str().unwrap().contains("page one"));
        assert!(pages[1]["text"].as_str().unwrap().contains("page two"));
        assert_eq!(
            job.scenes
                .iter()
                .map(|scene| scene.page)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert!(!root.join(&id).join("video.mp4").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn malformed_pdf_fails_before_review_or_artifact_creation() {
        assert!(executable(&["pdftotext"]).is_ok(), "Poppler is required");
        let root = temp_root("malformed-pdf");
        let s = state(root.clone());
        let id = create_job(&s, "malformed.pdf", b"%PDF-1.7\nnot a valid PDF body").unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while s.jobs.lock().unwrap()[&id].status == "processing" && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        let job = s.jobs.lock().unwrap()[&id].clone();
        assert_eq!(job.status, "failed");
        assert_eq!(job.stages["Ingestion"], "failed");
        assert!(!root.join(&id).join("document.json").exists());
        assert!(!root.join(&id).join("video.mp4").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn encrypted_pdf_fails_without_password_or_artifacts() {
        assert!(executable(&["pdftotext"]).is_ok(), "Poppler is required");
        let root = temp_root("encrypted-pdf");
        let s = state(root.clone());
        let bytes = include_bytes!("../tests/fixtures/encrypted_fixture.pdf");
        let id = create_job(&s, "encrypted_fixture.pdf", bytes).unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while s.jobs.lock().unwrap()[&id].status == "processing" && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        let job = s.jobs.lock().unwrap()[&id].clone();
        assert_eq!(job.status, "failed");
        assert_eq!(job.stages["Ingestion"], "failed");
        assert!(!root.join(&id).join("document.json").exists());
        assert!(!root.join(&id).join("video.mp4").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn image_only_pdf_fails_with_explicit_ocr_message() {
        assert!(executable(&["pdftotext"]).is_ok(), "Poppler is required");
        let root = temp_root("image-only-pdf");
        let s = state(root.clone());
        let bytes = include_bytes!("../tests/fixtures/image_only_fixture.pdf");
        let id = create_job(&s, "image_only_fixture.pdf", bytes).unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while s.jobs.lock().unwrap()[&id].status == "processing" && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        let job = s.jobs.lock().unwrap()[&id].clone();
        assert_eq!(job.status, "failed");
        assert_eq!(job.stages["Ingestion"], "failed");
        assert!(
            job.events
                .last()
                .unwrap()
                .message
                .contains("OCR is not implemented")
        );
        assert!(!root.join(&id).join("document.json").exists());
        assert!(!root.join(&id).join("video.mp4").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn real_preview_only_after_approval() {
        for tool in ["ffmpeg", "ffprobe"] {
            assert!(
                executable(&[tool]).is_ok(),
                "{tool} required for media integration test"
            );
        }
        assert!(
            executable(&["espeak-ng", "espeak"]).is_ok(),
            "eSpeak NG required for media integration test"
        );
        let root = temp_root("preview");
        let s = state(root.clone());
        let data = include_bytes!("../demo.txt");
        let id = create_job(&s, "demo.txt", data).unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while s.jobs.lock().unwrap()[&id].status == "processing" && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(s.jobs.lock().unwrap()[&id].status, "review");
        assert!(!root.join(&id).join("video.mp4").exists());
        approve(&s, &id).unwrap();
        let deadline = Instant::now() + Duration::from_secs(90);
        while s.jobs.lock().unwrap()[&id].status == "processing" && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(50));
        }
        let job = s.jobs.lock().unwrap()[&id].clone();
        assert_eq!(
            job.status,
            "preview",
            "{:?}",
            job.events.last().map(|e| &e.message)
        );
        assert!(job.stages.values().all(|x| x == "done"));
        let dir = root.join(&id);
        assert!(fs::metadata(dir.join("video.mp4")).unwrap().len() > 0);
        assert!(
            fs::read_to_string(dir.join("captions.vtt"))
                .unwrap()
                .contains("WEBVTT")
        );
        let qa: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join("qa.json")).unwrap()).unwrap();
        assert_eq!(qa["decode"], "pass");
        assert!(approve(&s, &id).is_err());
        let _ = fs::remove_dir_all(root);
    }
}
