use std::{fs, path::PathBuf, process::Command};

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("notker-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn run(&self, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_notker"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn default_output_warns_on_stderr_and_preserves_input() {
    let dir = TempDir::new("nabc");
    let source = "nabc-lines: 1;\n%%\n(c4) A(g|pu)men(h|vi)";
    fs::write(dir.0.join("Cântico.gabc"), source).unwrap();
    let result = dir.run(&["Cântico.gabc"]);
    assert!(result.status.success());
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(stderr.contains("aviso: Cântico.gabc:1: NABC"));
    assert_eq!(
        fs::read_to_string(dir.0.join("Cântico.gabc")).unwrap(),
        source
    );
    assert!(
        fs::read_to_string(dir.0.join("Cântico.gly"))
            .unwrap()
            .contains("g|pu h|vi")
    );
}

#[test]
fn failed_conversion_leaves_an_existing_destination_intact() {
    let dir = TempDir::new("error");
    fs::write(dir.0.join("bad.gabc"), "%%\nA(g").unwrap();
    fs::write(dir.0.join("out.gly"), "anterior").unwrap();
    let result = dir.run(&["bad.gabc", "-o", "out.gly"]);
    assert!(!result.status.success());
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("linha 2")
    );
    assert_eq!(
        fs::read_to_string(dir.0.join("out.gly")).unwrap(),
        "anterior"
    );
}

#[test]
fn explicit_destination_and_invalid_paths() {
    let dir = TempDir::new("paths");
    fs::write(dir.0.join("a.gabc"), "%%\nA(g)").unwrap();
    assert!(!dir.run(&["a.gabc", "a.gabc"]).status.success());
    assert!(!dir.run(&["missing.gabc"]).status.success());
    assert!(!dir.run(&["a.gabc", "missing/out.gly"]).status.success());
    for args in [&["a.gabc", "out.gly"][..], &["a.gabc", "-o", "out.gly"]] {
        let result = dir.run(args);
        assert!(result.status.success());
        assert!(result.stderr.is_empty());
        assert_eq!(
            fs::read_to_string(dir.0.join("out.gly")).unwrap(),
            "\\score\n\\m g\n\\l A\n"
        );
    }
}

#[test]
fn gabc_destination_preserves_source_syntax_without_gly_warnings() {
    let dir = TempDir::new("gabc");
    let source = "language: latin;\nnabc-lines: 1;\n%%\n(c4) A(g|pu)% nota\nmen(h|vi) (::)";
    fs::write(dir.0.join("input.gabc"), source).unwrap();
    for args in [
        &["input.gabc", "out.gabc"][..],
        &["input.gabc", "-o", "out.gabc"],
    ] {
        let result = dir.run(args);
        assert!(result.status.success());
        assert!(result.stderr.is_empty());
        assert_eq!(fs::read_to_string(dir.0.join("out.gabc")).unwrap(), source);
    }
    assert!(!dir.run(&["input.gabc", "./input.gabc"]).status.success());
    assert!(!dir.run(&["input.gabc", "out.txt"]).status.success());
}

#[test]
fn invalid_gabc_cannot_replace_a_valid_score() {
    let dir = TempDir::new("gabc-error");
    fs::write(dir.0.join("bad.gabc"), "%%\nA(g").unwrap();
    fs::write(dir.0.join("out.gabc"), "%%\nA(h)").unwrap();
    let result = dir.run(&["bad.gabc", "out.gabc"]);
    assert!(!result.status.success());
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("linha 2")
    );
    assert_eq!(
        fs::read_to_string(dir.0.join("out.gabc")).unwrap(),
        "%%\nA(h)"
    );
}

#[test]
fn gly_default_output_is_gabc_and_explicit_gly_is_lossless() {
    let dir = TempDir::new("gly");
    let source = "% nota\n\\m c4 g h ::\n\\l A -- men.";
    fs::write(dir.0.join("a.gly"), source).unwrap();
    assert!(dir.run(&["a.gly"]).status.success());
    assert_eq!(
        fs::read_to_string(dir.0.join("a.gabc")).unwrap(),
        "% nota\n%%\n(c4) A(g)men.(h) (::)\n"
    );
    assert!(dir.run(&["a.gly", "-o", "b.gly"]).status.success());
    assert_eq!(fs::read_to_string(dir.0.join("b.gly")).unwrap(), source);
    assert!(!dir.run(&["a.gly", "a.gly"]).status.success());
}

#[test]
fn validates_the_whole_collection_before_writing_numbered_outputs() {
    let dir = TempDir::new("collection");
    let source = "\\score\n\\m g\n\\score\n\\m h\n";
    fs::write(dir.0.join("music.gly"), source).unwrap();
    fs::write(dir.0.join("music_2.gabc"), "anterior").unwrap();
    assert!(!dir.run(&["music.gly"]).status.success());
    assert!(!dir.0.join("music_1.gabc").exists());
    assert_eq!(
        fs::read_to_string(dir.0.join("music_2.gabc")).unwrap(),
        "anterior"
    );
    assert!(dir.run(&["music.gly", "book.gabc"]).status.success());
    assert_eq!(
        fs::read_to_string(dir.0.join("book_1.gabc")).unwrap(),
        "%%\n(g)\n"
    );
    assert_eq!(
        fs::read_to_string(dir.0.join("book_2.gabc")).unwrap(),
        "%%\n(h)\n"
    );
    assert!(!dir.0.join("book.gabc").exists());
}

#[test]
fn malformed_gly_cannot_replace_either_output_format() {
    let dir = TempDir::new("gly-error");
    fs::write(dir.0.join("bad.gly"), "\\m (g h").unwrap();
    for name in ["out.gly", "out.gabc"] {
        fs::write(dir.0.join(name), "anterior").unwrap();
        let result = dir.run(&["bad.gly", name]);
        assert!(!result.status.success());
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .contains("linha 1")
        );
        assert_eq!(fs::read_to_string(dir.0.join(name)).unwrap(), "anterior");
    }
}
