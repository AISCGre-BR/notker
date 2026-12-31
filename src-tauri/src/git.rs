//! Inspeção local e somente leitura do arquivo vinculado à revisão do editor.
use crate::editor::SharedEditor;
use serde::Serialize;
use std::{
    ffi::OsStr,
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
};
use tauri::State;

const LIMIT: usize = 256 * 1024;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitInfo {
    state: &'static str,
    branch: String,
    root: String,
    status: String,
    history: String,
    staged: String,
    unstaged: String,
    truncated: bool,
}

impl GitInfo {
    fn empty(state: &'static str) -> Self {
        Self {
            state,
            branch: String::new(),
            root: String::new(),
            status: String::new(),
            history: String::new(),
            staged: String::new(),
            unstaged: String::new(),
            truncated: false,
        }
    }
}

struct Output {
    ok: bool,
    text: String,
    truncated: bool,
}

fn git(dir: &Path, args: &[&OsStr]) -> std::io::Result<Output> {
    git_input(dir, args, None)
}

fn git_input(dir: &Path, args: &[&OsStr], input: Option<&str>) -> std::io::Result<Output> {
    let mut command = Command::new("git");
    command
        .current_dir(dir)
        .args([
            "--no-pager",
            "--no-optional-locks",
            "--literal-pathspecs",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.quotePath=false",
            "-c",
            "color.ui=false",
        ])
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        // Não permitir fetch implícito de objetos de um clone parcial.
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_ALLOW_PROTOCOL", "")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_EXTERNAL_DIFF")
        .env_remove("GIT_CONFIG_COUNT")
        .env_remove("GIT_CONFIG_PARAMETERS")
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() })
        .stderr(Stdio::null())
        .stdout(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let mut child = command.spawn()?;
    if let Some(input) = input {
        // blame lê todo o conteúdo antes de emitir o resultado. Se Git rejeitar
        // o arquivo, pode fechar o pipe antecipadamente.
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    }
    let mut bytes = Vec::new();
    child
        .stdout
        .take()
        .unwrap()
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut bytes)?;
    let truncated = bytes.len() > LIMIT;
    if truncated {
        bytes.truncate(LIMIT);
        let _ = child.kill();
    }
    let ok = child.wait()?.success() || truncated;
    Ok(Output {
        ok,
        text: String::from_utf8_lossy(&bytes).into_owned(),
        truncated,
    })
}

fn inspect(path: &Path) -> GitInfo {
    let Some(dir) = path.parent() else {
        return GitInfo::empty("unsaved");
    };
    let Some(name) = path.file_name() else {
        return GitInfo::empty("unsaved");
    };
    let query = |args: &[&str]| git(dir, &args.iter().map(OsStr::new).collect::<Vec<_>>());
    let scoped = |args: &[&str]| {
        let mut arguments: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        arguments.extend([OsStr::new("--"), name]);
        git(dir, &arguments)
    };
    let root = match query(&["rev-parse", "--show-toplevel"]) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return GitInfo::empty("missing"),
        Ok(out) if out.ok => out.text.trim_end().to_owned(),
        _ => return GitInfo::empty("outside"),
    };
    let mut result = GitInfo::empty("ready");
    result.root = root;
    result.branch = query(&["symbolic-ref", "--quiet", "--short", "HEAD"])
        .ok()
        .filter(|o| o.ok)
        .or_else(|| {
            query(&["rev-parse", "--short", "HEAD"])
                .ok()
                .filter(|o| o.ok)
        })
        .map(|o| o.text.trim_end().to_owned())
        .unwrap_or_default();
    let queries = [
        scoped(&[
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
            "--ignored=matching",
        ]),
        scoped(&[
            "log",
            "-20",
            "--no-show-signature",
            "--date=short",
            "--format=%h %ad %s",
        ]),
        scoped(&[
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--no-renames",
            "--cached",
        ]),
        scoped(&["diff", "--no-ext-diff", "--no-textconv", "--no-renames"]),
    ];
    for (i, output) in queries.into_iter().enumerate() {
        match output {
            Ok(out) if out.ok => {
                result.truncated |= out.truncated;
                match i {
                    0 => result.status = out.text,
                    1 => result.history = out.text,
                    2 => result.staged = out.text,
                    _ => result.unstaged = out.text,
                }
            }
            // A branch without commits has no log yet.
            _ if i == 1 && !query(&["rev-parse", "--verify", "HEAD"]).is_ok_and(|o| o.ok) => {}
            _ => return GitInfo::empty("error"),
        }
    }
    result
}

#[tauri::command(async)]
pub fn git_document(editor: State<'_, SharedEditor>) -> GitInfo {
    let path = editor
        .lock()
        .unwrap()
        .file
        .as_ref()
        .map(|file| file.path().to_path_buf());
    path.map(|path| inspect(&path))
        .unwrap_or_else(|| GitInfo::empty("unsaved"))
}

/// Autoria da linha do rascunho atual, não da posição equivalente no arquivo salvo.
#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LineBlame {
    state: &'static str,
    commit: String,
    author: String,
    timestamp: i64,
    timezone: String,
    summary: String,
}

impl LineBlame {
    fn state(state: &'static str) -> Self {
        Self { state, ..Self::default() }
    }
}

fn blame(path: &Path, text: &str, line: usize) -> LineBlame {
    if line == 0 || line > text.lines().count() {
        return LineBlame::state("empty");
    }
    if text.len() > 4 * 1024 * 1024 {
        return LineBlame::state("large");
    }
    // Um projeto JSON não tem correspondência 1:1 com as linhas do GABC.
    if notker::document::Format::from_path(path) != Some(notker::document::Format::Gabc) {
        return LineBlame::state("unsupported");
    }
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return LineBlame::state("unsaved");
    };
    let range = format!("{line},{line}");
    let result = git_input(dir, &[
        OsStr::new("blame"), OsStr::new("--line-porcelain"), OsStr::new("--no-textconv"),
        OsStr::new("--contents"), OsStr::new("-"),
        OsStr::new("-L"), OsStr::new(&range),
        OsStr::new("--"), name,
    ], Some(text));
    let result = match result {
        Ok(out) if out.ok && !out.truncated => out,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return LineBlame::state("missing"),
        _ => {
            let query = |args: &[&str]| git(dir, &args.iter().map(OsStr::new).collect::<Vec<_>>());
            if query(&["rev-parse", "--is-inside-work-tree"]).is_ok_and(|out| out.ok && out.text.trim() == "true") {
                let tracked = git(dir, &[OsStr::new("ls-files"), OsStr::new("--error-unmatch"), OsStr::new("--"), name])
                    .is_ok_and(|out| out.ok);
                let committed = query(&["rev-parse", "--verify", "HEAD"]).is_ok_and(|out| out.ok);
                if !tracked || !committed { return LineBlame::state("uncommitted"); }
            }
            return LineBlame::state("unavailable");
        }
    };
    let mut lines = result.text.lines();
    let Some(commit) = lines.next().and_then(|line| line.split_whitespace().next()) else {
        return LineBlame::state("unavailable");
    };
    if !matches!(commit.len(), 40 | 64) || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return LineBlame::state("unavailable");
    }
    if commit.bytes().all(|b| b == b'0') {
        return LineBlame::state("uncommitted");
    }
    let mut blame = LineBlame { state: "committed", commit: commit.into(), ..LineBlame::default() };
    for line in lines.take_while(|line| !line.starts_with('\t')) {
        if let Some(author) = line.strip_prefix("author ") {
            blame.author = author.into();
        } else if let Some(time) = line.strip_prefix("author-time ") {
            blame.timestamp = time.parse().unwrap_or_default();
        } else if let Some(tz) = line.strip_prefix("author-tz ") {
            blame.timezone = tz.into();
        } else if let Some(summary) = line.strip_prefix("summary ") {
            blame.summary = summary.into();
        }
    }
    blame
}

#[tauri::command(async)]
pub fn git_line_blame(editor: State<'_, SharedEditor>, text: String, line: usize, path: String) -> LineBlame {
    let saved = editor.lock().unwrap().file.as_ref().map(|file| file.path().to_path_buf());
    // O caminho enviado é apenas uma proteção contra respostas da peça anterior.
    match saved {
        Some(saved) if saved == Path::new(&path) => blame(&saved, &text, line),
        _ => LineBlame::state("unsaved"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    #[test]
    fn local_inspection_is_scoped_and_read_only() {
        let dir = std::env::temp_dir().join(format!(
            "notker-git-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("ab [c].gabc");
        let other = dir.join("other.gabc");
        fs::write(&path, "%%\n(c4) A(g) (::)\n").unwrap();
        fs::write(&other, "%%\n(c4) B(h) (::)\n").unwrap();
        let run = |args: &[&str]| {
            let result = Command::new("git")
                .current_dir(&dir)
                .args(args)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
        };
        assert_eq!(inspect(&path).state, "outside");
        run(&["init", "-q"]);
        let untracked = inspect(&path);
        assert_eq!(blame(&path, "%%\n(c4) A(g) (::)\n", 1).state, "uncommitted");
        assert_eq!(untracked.state, "ready");
        assert!(untracked.status.contains("??"));
        assert!(!untracked.status.contains("other"));
        run(&[
            "--literal-pathspecs",
            "add",
            "--",
            "ab [c].gabc",
            "other.gabc",
        ]);
        assert!(inspect(&path).staged.contains("A(g)"));
        run(&[
            "-c",
            "user.name=Notker Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--no-gpg-sign",
            "-qm",
            "Initial",
        ]);
        fs::write(&path, "%%\n(c4) A(h) (::)\n").unwrap();
        fs::write(&other, "%%\n(c4) B(j) (::)\n").unwrap();
        let before = fs::read(dir.join(".git/index")).unwrap();
        let draft = "%%\n(c4) A(j) (::)\n";
        let first = blame(&path, draft, 1);
        assert_eq!(first.state, "committed");
        assert_eq!(first.author, "Notker Test");
        assert_eq!(first.summary, "Initial");
        assert_eq!(first.commit.len(), 40);
        assert!(first.timestamp > 0);
        assert_eq!(blame(&path, draft, 2).state, "uncommitted");
        let shifted = "% comment\n%%\n(c4) A(g) (::)\n";
        assert_eq!(blame(&path, shifted, 1).state, "uncommitted");
        assert_eq!(blame(&path, shifted, 3).commit, first.commit);
        assert_eq!(blame(&path, draft, 3).state, "empty");
        let info = inspect(&path);
        assert_eq!(info.state, "ready");
        assert!(info.history.contains("Initial"));
        assert!(info.unstaged.contains("A(h)"));
        assert!(!info.unstaged.contains("other.gabc"));
        assert!(info.staged.is_empty());
        assert_eq!(before, fs::read(dir.join(".git/index")).unwrap());
        fs::remove_dir_all(dir).unwrap();
    }
}
