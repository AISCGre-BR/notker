//! Ferramentas independentes do documento ativo. Nunca alteram o histórico.
use notker::document::{Format, Revision};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

#[tauri::command]
pub async fn format_gabc(text: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let formatted = match lsp(&text, Request::Format) {
            Ok(value) => apply_edits(&text, value)?,
            Err(_) => local_format(&text),
        };
        let original = Revision::parse(Format::Gabc, &text)?;
        let reopened = Revision::parse(Format::Gabc, &formatted)?;
        if crate::editor::normalize(original.document)
            != crate::editor::normalize(reopened.document)
        {
            return Err("A formatação poderia alterar a partitura.".into());
        }
        Ok(formatted)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(serde::Deserialize)]
struct Position {
    line: usize,
    character: usize,
}
#[derive(serde::Deserialize)]
struct Range {
    start: Position,
    end: Position,
}
#[derive(serde::Deserialize)]
struct Edit {
    range: Range,
    #[serde(rename = "newText")]
    text: String,
}

fn apply_edits(source: &str, result: Value) -> Result<String, String> {
    if result.is_null() {
        return Ok(source.to_owned());
    }
    let edits: Vec<Edit> = serde_json::from_value(result).map_err(|e| e.to_string())?;
    let mut starts = vec![0];
    starts.extend(source.match_indices('\n').map(|(i, _)| i + 1));
    let invalid = "Intervalo inválido enviado pelo gregorio-lsp";
    // O LSP usa colunas UTF-16. As fatias de texto no Rust usam bytes.
    let offset = |pos: Position| -> Result<usize, String> {
        let start = *starts.get(pos.line).ok_or(invalid)?;
        let mut column = 0;
        let mut byte = start;
        for c in source[start..].chars() {
            if column >= pos.character || c == '\n' {
                break;
            }
            column += c.len_utf16();
            byte += c.len_utf8();
        }
        if column != pos.character {
            return Err(invalid.into());
        }
        Ok(byte)
    };
    let mut spans = Vec::new();
    for edit in edits {
        let start = offset(edit.range.start)?;
        let end = edit.range.end;
        // O gregorio-lsp 0.9.4 substitui o documento inteiro e devolve o
        // comprimento em bytes da última linha, mesmo com texto acentuado.
        let full_document = start == 0
            && end.line == starts.len() - 1
            && end.character == source.len() - starts[end.line];
        let end = if full_document {
            source.len()
        } else {
            offset(end)?
        };
        spans.push((start, end, edit.text));
    }
    spans.sort_by_key(|span| span.0);
    let mut formatted = String::new();
    let mut cursor = 0;
    for (start, end, text) in spans {
        if end < start || start < cursor {
            return Err(invalid.into());
        }
        formatted.push_str(&source[cursor..start]);
        formatted.push_str(&text);
        cursor = end;
    }
    formatted.push_str(&source[cursor..]);
    Ok(formatted)
}

fn local_format(text: &str) -> String {
    let mut lines = Vec::new();
    let mut header = true;
    for raw in text.lines() {
        let line = raw.trim_end();
        if header && line.trim() == "%%" {
            header = false;
            lines.push("%%".to_string());
        } else if header
            && !line.contains('%')
            && line
                .trim_start()
                .starts_with(|c: char| c.is_ascii_alphabetic())
            && let Some((key, value)) = line.split_once(':')
            && key
                .trim()
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
            && line.ends_with(';')
        {
            lines.push(format!("{}: {}", key.trim(), value.trim_start()))
        } else {
            lines.push(line.to_owned())
        }
    }
    lines.join("\n").trim_end().to_string() + "\n"
}

fn send(out: &mut impl Write, value: Value) -> std::io::Result<()> {
    let data = value.to_string();
    write!(out, "Content-Length: {}\r\n\r\n{}", data.len(), data)?;
    out.flush()
}
fn read_message(reader: &mut impl BufRead) -> Option<Value> {
    let mut size = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        if line.trim().is_empty() {
            break;
        }
        if let Some((key, value)) = line.split_once(':')
            && key.eq_ignore_ascii_case("Content-Length")
        {
            size = value.trim().parse::<usize>().ok()
        }
    }
    let size = size?;
    if size > 16 * 1024 * 1024 {
        return None;
    }
    let mut bytes = vec![0; size];
    reader.read_exact(&mut bytes).ok()?;
    serde_json::from_slice(&bytes).ok()
}

#[derive(Clone, Copy, PartialEq)]
enum Request {
    Diagnostics,
    Format,
}

fn lsp(text: &str, request: Request) -> Result<Value, String> {
    let name = format!("gregorio-lsp{}", std::env::consts::EXE_SUFFIX);
    let installed = std::env::current_exe()
        .ok()
        .map(|exe| exe.with_file_name(&name));
    // cargo run e cargo test não passam pela cópia de externalBin do Tauri.
    #[cfg(debug_assertions)]
    let dev = Some(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("binaries")
            .join(format!(
                "gregorio-lsp-{}{}",
                env!("TAURI_ENV_TARGET_TRIPLE"),
                std::env::consts::EXE_SUFFIX
            )),
    );
    #[cfg(not(debug_assertions))]
    let dev = None;
    let binary = installed
        .into_iter()
        .chain(dev)
        .find(|file| file.is_file())
        .unwrap_or_else(|| name.into());
    exchange(Command::new(binary), text, request)
}

fn exchange(mut command: Command, text: &str, request: Request) -> Result<Value, String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| {
            format!(
                "Não foi possível executar {}: {e}",
                command.get_program().to_string_lossy()
            )
        })?;
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let (tx, rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        while let Some(value) = read_message(&mut output) {
            if tx.send(value).is_err() {
                break;
            }
        }
    });
    let deadline = Instant::now() + Duration::from_secs(4);
    let result = (|| {
        let uri = "file:///notker-draft.gabc";
        send(&mut input,json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":std::process::id(),"rootUri":null,"capabilities":{}}})).map_err(|e|e.to_string())?;
        loop {
            let value = rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|_| "gregorio-lsp não respondeu".to_owned())?;
            if value["id"] == 1 {
                if value.get("error").is_some() {
                    return Err("gregorio-lsp recusou a inicialização".into());
                }
                break;
            }
        }
        send(
            &mut input,
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        )
        .map_err(|e| e.to_string())?;
        send(&mut input,json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"gabc","version":1,"text":text}}})).map_err(|e|e.to_string())?;
        if request == Request::Format {
            send(&mut input,json!({"jsonrpc":"2.0","id":2,"method":"textDocument/formatting","params":{"textDocument":{"uri":uri},"options":{"tabSize":2,"insertSpaces":true}}})).map_err(|e|e.to_string())?;
        }
        loop {
            let value = rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|_| "gregorio-lsp não enviou diagnósticos".to_owned())?;
            if request == Request::Format && value["id"] == 2 {
                if let Some(error) = value.get("error") {
                    return Err(error["message"].to_string());
                }
                return Ok(value["result"].clone());
            }
            if request == Request::Diagnostics
                && value["method"] == "textDocument/publishDiagnostics"
                && value["params"]["uri"] == uri
            {
                return Ok(value["params"]["diagnostics"].clone());
            }
            if let Some(id) = value.get("id") {
                let _ = send(&mut input, json!({"jsonrpc":"2.0","id":id,"result":null}));
            }
        }
    })();
    drop(input);
    let _ = child.kill();
    let _ = child.wait();
    drop(rx);
    let _ = reader.join();
    result
}
#[tauri::command]
pub async fn gabc_diagnostics(text: String) -> Result<Vec<Value>, String> {
    tauri::async_runtime::spawn_blocking(move || lsp(&text, Request::Diagnostics))
        .await
        .map_err(|e| e.to_string())?
        .and_then(|list| serde_json::from_value(list).map_err(|e| e.to_string()))
}
#[tauri::command]
pub fn clean_gabc(text: String) -> Result<String, String> {
    let mut revision = Revision::parse(Format::Gabc, &text)?;
    let score = revision
        .document
        .scores_mut()
        .next()
        .ok_or("Sem partitura")?;
    crate::clean::clean(
        score,
        crate::clean::Clean {
            episemas: true,
            ictus: true,
            moras: true,
            ..Default::default()
        },
    );
    revision.gabc_source(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    // Este teste chama o servidor empacotado sem recorrer ao formatador local.
    #[test]
    #[ignore = "execute tools/build-sidecar.sh antes de testar o servidor real"]
    fn gregorio_lsp_sidecar() {
        let broken = "office-part: Test;\nmode: 1;\n%%\n(z) Test(f) Te(f|vi)st(g) Te(gwf)st (c4) (c3) Test(f)\n";
        let list = lsp(broken, Request::Diagnostics).unwrap();
        let entries = list.as_array().unwrap();
        assert!(entries.len() >= 2, "{entries:?}");
        assert!(entries.iter().any(|d| d["severity"] == 1));
        assert!(entries.iter().any(|d| d["severity"] == 2));
        let text = "name: Kyrie;\nnabc-lines: 1;\n%%\n(c4)    A(h|vi)    (::)\n";
        let score = |source: &str| {
            crate::editor::normalize(Revision::parse(Format::Gabc, source).unwrap().document)
        };
        for source in [
            text,
            include_str!("../../examples/edicao-07-nabc.gabc"),
            "name: Kyrie;\n%%\n(c4)    Á(h)    (::)",
        ] {
            let formatted = apply_edits(source, lsp(source, Request::Format).unwrap()).unwrap();
            if source == text {
                assert_ne!(formatted, source);
                assert!(formatted.contains("A(h|vi)"));
            }
            assert_eq!(score(source), score(&formatted));
            let again = apply_edits(&formatted, lsp(&formatted, Request::Format).unwrap()).unwrap();
            assert_eq!(formatted, again);
        }
    }

    #[test]
    fn format_preserves_nabc_and_comments() {
        let text = "name:Test;  \nnabc-lines: 1;\n%%\n(c4) A(h.|vi) % pontuação\n(::)  ";
        let output = local_format(text);
        assert_eq!(
            output,
            "name: Test;\nnabc-lines: 1;\n%%\n(c4) A(h.|vi) % pontuação\n(::)\n"
        );
        assert_eq!(local_format(&output), output);
        let clean = clean_gabc(text.into()).unwrap();
        assert!(clean.contains("A(h|vi)"));
        assert!(clean.contains("% pontuação"));
    }
    #[test]
    fn lsp_format_positions_and_order() {
        let edit = |line: usize, col: usize| json!({"newText":" ","range":{"start":{"line":line,"character":col},"end":{"line":line,"character":col}}});
        let text = "name:Á;\n🎵:B;";
        assert_eq!(
            apply_edits(text, json!([edit(1, 3), edit(0, 5)])).unwrap(),
            "name: Á;\n🎵: B;"
        );
        assert!(apply_edits(text, json!([edit(1, 1)])).is_err());
    }
    #[test]
    fn exchange_with_local_server() {
        // O mesmo transporte é usado nos pacotes de produção. O servidor de
        // teste responde apenas às mensagens esperadas e não acessa a rede.
        if !cfg!(unix) {
            return;
        }
        let mut command = Command::new("python3");
        command.args(["-c", r#"
import json,sys
def receive():
    size=int(sys.stdin.buffer.readline().split(b':')[1])
    assert sys.stdin.buffer.readline().strip()==b''
    return json.loads(sys.stdin.buffer.read(size))
def send(payload):
    body=json.dumps(dict(jsonrpc='2.0',**payload),ensure_ascii=False).encode()
    sys.stdout.buffer.write(b'Content-Length: %d\r\n\r\n'%len(body)+body)
    sys.stdout.buffer.flush()
assert receive()['method']=='initialize'
send({'id':1,'result':{'capabilities':{}}})
assert receive()['method']=='initialized'
opened=receive()['params']['textDocument']
assert opened['text']=='á'
send({'id':99,'method':'workspace/configuration','params':{'items':[]}})
assert receive()['id']==99
send({'method':'textDocument/publishDiagnostics','params':{'uri':opened['uri'],'diagnostics':[{'severity':1,'message':'Episema'},{'severity':2,'message':'Mora'}]}})
"#]);
        let values = exchange(command, "á", Request::Diagnostics).unwrap();
        assert_eq!(values[0]["message"], "Episema");
        assert_eq!(values[1]["severity"], 2);
    }
    #[test]
    fn diagnostics_use_byte_length_and_keep_unicode_positions() {
        let response = json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"diagnostics":[{"severity":1,"message":"Sílaba inválida"},{"severity":2,"message":"Episema"}]}});
        let mut buffer = vec![];
        send(&mut buffer, response.clone()).unwrap();
        let parsed = read_message(&mut std::io::Cursor::new(buffer)).unwrap();
        assert_eq!(parsed, response);
    }
}
