//! Ferramentas independentes do documento ativo. Nunca alteram o histórico.
use notker::{document::{Format, Revision}, conversion};
use serde_json::{json, Value};
use std::{io::{BufRead, BufReader, Read, Write}, process::{Command, Stdio}, sync::mpsc, time::{Duration, Instant}};

#[tauri::command]
pub fn format_gabc(text: String) -> Result<String, String> {
    let revision=Revision::parse(Format::Gabc,&text)?;
    let score=revision.document.scores().next().ok_or("Sem partitura")?;
    let converted=conversion::to_gabc(score).map_err(|e|e.to_string())?;
    // Preserve o documento original se a normalização não for musicalmente equivalente.
    // A conversão preserva comentários e cabeçalhos, mas pode reorganizar linhas.
    let reopened=Revision::parse(Format::Gabc,&converted.text)?;
    let a=score.groups.iter().map(|g| (&g.lyric,g.notation())).collect::<Vec<_>>();
    let b=reopened.document.scores().next().unwrap().groups.iter().map(|g| (&g.lyric,g.notation())).collect::<Vec<_>>();
    if a!=b || !converted.warnings.is_empty() {return Err("A formatação poderia alterar a partitura.".into())}
    Ok(converted.text)
}

fn send(out:&mut impl Write,value:Value)->std::io::Result<()> {
    let data=value.to_string();
    write!(out,"Content-Length: {}\r\n\r\n{}",data.len(),data)?;
    out.flush()
}
fn read_message(reader:&mut impl BufRead)->Option<Value> {
    let mut size=None;
    loop {
        let mut line=String::new();
        if reader.read_line(&mut line).ok()?==0 {return None}
        if line.trim().is_empty(){break}
        if let Some((key,value))=line.split_once(':') {
            if key.eq_ignore_ascii_case("Content-Length"){size=value.trim().parse::<usize>().ok()}
        }
    }
    let size=size?;
    if size>16*1024*1024{return None}
    let mut bytes=vec![0;size];
    reader.read_exact(&mut bytes).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn lsp(text:&str)->Result<Vec<Value>,String> {
    let mut child=Command::new("gregorio-lsp").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()
        .map_err(|_|"gregorio-lsp não encontrado no PATH".to_owned())?;
    let mut input=child.stdin.take().unwrap();
    let mut output=BufReader::new(child.stdout.take().unwrap());
    let (tx,rx)=mpsc::channel();
    let reader=std::thread::spawn(move || while let Some(value)=read_message(&mut output) {if tx.send(value).is_err(){break}});
    let deadline=Instant::now()+Duration::from_secs(4);
    let result=(||{
        let uri="file:///notker-draft.gabc";
        send(&mut input,json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":std::process::id(),"rootUri":null,"capabilities":{}}})).map_err(|e|e.to_string())?;
        loop {
            let value=rx.recv_timeout(deadline.saturating_duration_since(Instant::now())).map_err(|_|"gregorio-lsp não respondeu".to_owned())?;
            if value["id"]==1 {
                if value.get("error").is_some(){return Err("gregorio-lsp recusou a inicialização".into())}
                break
            }
        }
        send(&mut input,json!({"jsonrpc":"2.0","method":"initialized","params":{}})).map_err(|e|e.to_string())?;
        send(&mut input,json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"gabc","version":1,"text":text}}})).map_err(|e|e.to_string())?;
        loop {
            let value=rx.recv_timeout(deadline.saturating_duration_since(Instant::now())).map_err(|_|"gregorio-lsp não enviou diagnósticos".to_owned())?;
            if value["method"]=="textDocument/publishDiagnostics" && value["params"]["uri"]==uri {
                return Ok(value["params"]["diagnostics"].as_array().cloned().unwrap_or_default())
            }
            if let Some(id)=value.get("id") {let _=send(&mut input,json!({"jsonrpc":"2.0","id":id,"result":null}));}
        }
    })();
    drop(input);
    let _=child.kill();
    let _=child.wait();
    drop(rx);
    let _=reader.join();
    result
}
#[tauri::command]
pub async fn gabc_diagnostics(text:String)->Result<Vec<Value>,String> {
    tauri::async_runtime::spawn_blocking(move||lsp(&text)).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub fn clean_gabc(text:String)->Result<String,String>{
    let mut revision=Revision::parse(Format::Gabc,&text)?;
    let score=revision.document.scores_mut().next().ok_or("Sem partitura")?;
    crate::clean::clean(score,crate::clean::Clean{episemas:true,ictus:true,moras:true,..Default::default()});
    revision.gabc_source(0)
}
