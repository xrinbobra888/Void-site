use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    generate_index()?;
    if !(args.len() > 1 && args[1] == "build") {
        serve()?;
    }
    Ok(())
}

fn generate_index() -> Result<(), Box<dyn std::error::Error>> {
    ensure_placeholder()?;
    let content = fs::read_to_string("sylka.txt")?;
    let mut buttons_html = String::new();

    for line in content.lines() {
        let line = line.trim().trim_end_matches('\r');
        if line.is_empty() || line.starts_with("//") {
            continue;
        }

        let raw = if line.starts_with('#') {
            line[1..].trim().to_string()
        } else {
            line.to_string()
        };

        if raw.is_empty() {
            continue;
        }

        let (url, name, logo) = parse_line(&raw);
        if url.is_empty() {
            continue;
        }

        let safe_url = html_escape_attr(&url);
        let safe_name = html_escape(&name.replace('_', " "));
        let safe_logo = html_escape_attr(&logo);

        buttons_html.push_str(&format!(
            r#"<a href="{}" class="square-btn" target="_blank" rel="noopener"><img src="logoz/{}" alt="" class="btn-logo" onerror="this.style.display='none'"><span class="btn-name">{}</span></a>"#,
            safe_url, safe_logo, safe_name
        ));
        buttons_html.push('\n');
    }

    let css = fs::read_to_string("style.css").unwrap_or_else(|_| default_css());

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Void Company Oficial Site</title>
<link rel="icon" type="image/png" href="logoz/void_company_logo.png">
<style>
{css}
</style>
</head>
<body>
<div class="site-header">
  <img src="logoz/void_company_logo.png" alt="Void Company" class="site-logo" onerror="this.style.display='none'">
  <h1 class="site-title">Void Company Oficial Site</h1>
</div>
<div id="links">
{buttons}</div>
</body>
</html>"#,
        css = css,
        buttons = buttons_html
    );

    let mut file = fs::File::create("index.html")?;
    file.write_all(html.as_bytes())?;

    let count = buttons_html.matches("square-btn").count();
    println!("Done! Created {} buttons in index.html", count);
    Ok(())
}

fn default_css() -> String {
    "* { box-sizing: border-box; } body { margin:0; padding:30px 20px; min-height:100vh; display:flex; flex-direction:column; align-items:center; background:#000; color:#fff; font-family:Arial, Helvetica, sans-serif; } .site-header{width:100%;display:flex;flex-direction:row;align-items:center;justify-content:flex-start;gap:14px;margin:0 0 30px 0;} .site-logo{width:120px;height:120px;object-fit:contain;} .site-title{margin:0;font-size:32px;font-weight:700;text-align:left;color:#fff;} #links{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:10px;max-width:100%;width:100%;justify-items:center;} .square-btn{display:flex;flex-direction:column;align-items:center;justify-content:center;width:150px;height:150px;padding:10px;background:#000;border:2px solid #fff;color:#fff;text-align:center;font-size:14px;line-height:1.2;text-decoration:none;cursor:pointer;word-break:break-word;overflow:hidden;} .square-btn:hover{background:#111;} .btn-logo{width:64px;height:64px;object-fit:contain;margin-bottom:10px;} .btn-name{display:block;max-width:100%;}".to_string()
}

fn parse_line(raw: &str) -> (String, String, String) {
    if raw.contains('|') {
        let parts: Vec<&str> = raw.split('|').map(|s| s.trim()).collect();
        let url = parts.get(0).unwrap_or(&"").to_string();
        let mut name = parts.get(1).unwrap_or(&"").to_string();
        let mut logo = parts.get(2).unwrap_or(&"").to_string();
        if name.is_empty() {
            name = "Void Project".to_string();
        }
        if logo.is_empty() {
            logo = "placeholder.svg".to_string();
        }
        return (url, name, logo);
    }

    let parts: Vec<&str> = raw.split_whitespace().collect();
    if parts.is_empty() {
        return (String::new(), String::new(), String::new());
    }

    let url = parts[0].to_string();
    if parts.len() == 1 {
        return (url, "Void Project".to_string(), "placeholder.svg".to_string());
    }

    let last = parts[parts.len() - 1];
    let has_logo = last.ends_with(".png")
        || last.ends_with(".jpg")
        || last.ends_with(".jpeg")
        || last.ends_with(".svg")
        || last.ends_with(".webp");

    if has_logo && parts.len() >= 3 {
        let name = parts[1..parts.len() - 1].join(" ");
        let name = if name.is_empty() { "Void Project".to_string() } else { name };
        return (url, name, last.to_string());
    }

    if has_logo && parts.len() == 2 {
        return (url, "Void Project".to_string(), last.to_string());
    }

    let name = parts[1..].join(" ");
    let name = if name.is_empty() { "Void Project".to_string() } else { name };
    (url, name, "placeholder.svg".to_string())
}

fn ensure_placeholder() -> std::io::Result<()> {
    fs::create_dir_all("logoz")?;
    let path = "logoz/placeholder.svg";
    if !std::path::Path::new(path).exists() {
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"128\" height=\"128\">
  <rect width=\"128\" height=\"128\" fill=\"#111111\"/>
  <rect x=\"1\" y=\"1\" width=\"126\" height=\"126\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"2\"/>
  <text x=\"64\" y=\"60\" font-family=\"Arial, Helvetica, sans-serif\" font-size=\"28\" fill=\"#ffffff\" text-anchor=\"middle\">VOID</text>
  <text x=\"64\" y=\"90\" font-family=\"Arial, Helvetica, sans-serif\" font-size=\"16\" fill=\"#cccccc\" text-anchor=\"middle\">PROJECT</text>
</svg>";
        fs::write(path, svg)?;
    }
    Ok(())
}

fn serve() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("Site is running at http://localhost:8080");

    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "http://localhost:8080"])
        .spawn();

    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };

        let mut buffer = [0u8; 4096];
        let n = match stream.read(&mut buffer) {
            Ok(n) => n,
            Err(_) => continue,
        };
        if n == 0 {
            continue;
        }

        let request = String::from_utf8_lossy(&buffer[..n]);
        let path = request
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or("/");

        let path = path.trim_start_matches('/');
        let path = path.split('?').next().unwrap_or(path);
        let path = if path.is_empty() { "index.html" } else { path };
        let (status, content_type, body) = match fs::read(path) {
            Ok(bytes) => {
                let ct = match path.rsplit('.').next().unwrap_or("") {
                    "html" => "text/html; charset=utf-8",
                    "css" => "text/css; charset=utf-8",
                    "js" => "application/javascript; charset=utf-8",
                    "txt" => "text/plain; charset=utf-8",
                    "png" => "image/png",
                    "jpg" | "jpeg" => "image/jpeg",
                    "svg" => "image/svg+xml",
                    "webp" => "image/webp",
                    _ => "application/octet-stream",
                };
                ("200 OK", ct, bytes)
            }
            Err(_) => ("404 Not Found", "text/plain; charset=utf-8", b"404 Not Found".to_vec()),
        };

        let header = format!(
            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            status,
            content_type,
            body.len()
        );
        let _ = stream.write_all(header.as_bytes());
        let _ = stream.write_all(&body);
    }
    Ok(())
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn html_escape_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}