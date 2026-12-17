
use ara1351::grafico::chart_svg;
use ara1351::json::parse;
use ara1351::nucleo::{analyze, demo_input, summary_json, Script};
use ara1351::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;
const VERSION: &str = "1.0.0";
fn show(s: &Script, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1351 — Guia de Dança (demo, 2026-12-17)",
        "es" => "ARA 1351 — Guía de Danza (demo, 2026-12-17)",
        _ => "ARA 1351 — Dance Guide (demo, 2026-12-17)",
    };
    println!("{}", title);
    println!("{} ({})", s.title, s.style);
    for a in &s.acts {
        println!("- {:<22} {:>4.0} min  {:<8} {}", a.name, a.minutes, a.mood, a.steps.join(", "));
    }
    println!("{:.0} min · {} acts · {} steps · arc score {:.1}",
        s.total_minutes, s.acts.len(), s.step_count, s.arc_score);
    for w in &s.warnings { println!("warning: {}", w); }
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13510").expect("bind 127.0.0.1:13510");
    println!("ARA 1351 Dance Guide at http://127.0.0.1:13510");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok())).unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
        }
        let text = String::from_utf8_lossy(&raw).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut it = head.split_whitespace();
        let method = it.next().unwrap_or("");
        let path = it.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1351\",\"porta\":13510}"),
            ("GET", "/api/demo") => {
                let s = analyze(&demo_input()).unwrap();
                respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
            }
            ("POST", "/api/script") => match parse(body).and_then(|j| analyze(&j)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1351::json::esc(&e))),
            },
            _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    match cmd {
        "--version" | "version" => println!("ara1351 {}", VERSION),
        "demo" => {
            let s = analyze(&demo_input()).unwrap();
            if args.iter().any(|a| a == "--json") { println!("{}", summary_json(&s)); } else { show(&s, lang); }
        }
        "script" => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("");
            let text = std::fs::read_to_string(path).unwrap_or_else(|_| { eprintln!("cannot read {}", path); std::process::exit(2); });
            match parse(&text).and_then(|j| analyze(&j)) {
                Ok(s) => if args.iter().any(|a| a == "--json") { println!("{}", summary_json(&s)); } else { show(&s, lang); },
                Err(e) => { eprintln!("error: {}", e); std::process::exit(2); }
            }
        }
        "grafico" => {
            let s = analyze(&demo_input()).unwrap();
            let svg = chart_svg(&s);
            match args.get(1) {
                Some(p) => std::fs::write(p, svg).expect("write grafico"),
                None => print!("{}", svg),
            }
        }
        "serve" => serve(),
        _ => println!("ARA 1351 Dance Guide {}\nUsage:\n  ./bin/ara1351 demo [--json] [--lang en|pt|es]\n  ./bin/ara1351 script exemplo/roteiro.json [--json]\n  ./bin/ara1351 grafico [out.svg]\n  ./bin/ara1351 serve   # http://127.0.0.1:13510\n  ./bin/ara1351 --version", VERSION),
    }
}
