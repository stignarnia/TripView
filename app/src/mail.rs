//! The text of a file: an email as it was saved, a web page, or plain text. Only what the reading of flights needs, not a whole mail program.
use crate::{add, pdf};
use jiff::civil::Date;

/// The text, and the day it was sent, which says the year where the text does not.
pub fn text_of(bytes: &[u8]) -> Option<(String, Option<Date>)> {
    if bytes.starts_with(b"%PDF-") { return pdf::text(bytes).map(|t| (t, None)) }
    if bytes.contains(&0) { return None }
    let (head, body) = split(bytes);
    if ["from", "subject", "received", "mime-version", "date"].iter().filter(|h| header(&head, h).is_some()).count() >= 2 {
        let sent = header(&head, "date").and_then(|d| add::a_day(&d));
        return Some((format!("{}\n{}", header(&head, "subject").filter(|s| !s.contains("=?")).unwrap_or_default(), part(&head, body, 0)?), sent));
    }
    let t = decoded(bytes, "");
    Some((if t.trim_start().starts_with('<') { plain(&t) } else { t }, None))
}

/// The pictures and documents in a file: those of an email, or the file itself.
pub fn inside(bytes: &[u8]) -> Vec<Vec<u8>> {
    let (head, body) = split(bytes);
    if bytes.starts_with(b"%PDF-") || header(&head, "mime-version").or(header(&head, "content-type")).is_none() { return vec![bytes.to_vec()] }
    let mut out = vec![]; attached(&head, body, 0, &mut out); out
}
fn attached(head: &str, body: &[u8], deep: usize, out: &mut Vec<Vec<u8>>) {
    let kind = header(head, "content-type").unwrap_or_default();
    let what = kind.split(';').next().unwrap_or_default().trim().to_lowercase();
    if what.starts_with("multipart/") { if deep < 8 && let Some(mark) = setting(&kind, "boundary") { for p in parts(body, &mark) { let (h, b) = split(p); attached(&h, b, deep + 1, out) } } return }
    if out.len() >= 40 || !(what.starts_with("image/") || ["application/pdf", "application/octet-stream", crate::pkpass::KIND].contains(&what.as_str())) { return }
    if header(head, "content-transfer-encoding").is_some_and(|e| e.eq_ignore_ascii_case("base64")) { out.push(base64(body)) }
}
/// What lies between the marks of an email.
fn parts<'a>(body: &'a [u8], mark: &str) -> Vec<&'a [u8]> {
    let mark = format!("--{mark}").into_bytes();
    let mut cuts: Vec<usize> = (0..body.len()).filter(|i| body[*i..].starts_with(&mark) && (*i == 0 || body[i - 1] == b'\n')).collect();
    cuts.push(body.len());
    cuts.windows(2).filter_map(|w| { let p = &body[w[0] + mark.len()..w[1]]; if p.starts_with(b"--") { return None } Some(&p[p.iter().position(|b| *b == b'\n')? + 1..]) }).collect()
}
fn split(b: &[u8]) -> (String, &[u8]) {
    let end = (0..b.len()).find_map(|i| if b[i..].starts_with(b"\r\n\r\n") { Some((i, i + 4)) } else if b[i..].starts_with(b"\n\n") { Some((i, i + 2)) } else { None });
    let (a, z) = end.unwrap_or((b.len(), b.len()));
    // A header may go on in the next line, which then begins with a space.
    (String::from_utf8_lossy(&b[..a]).replace("\r\n", "\n").replace("\n ", " ").replace("\n\t", " "), &b[z..])
}
fn header(head: &str, name: &str) -> Option<String> { head.lines().find_map(|l| { let (n, v) = l.split_once(':')?; n.eq_ignore_ascii_case(name).then(|| v.trim().to_string()) }) }
/// `name=value` behind the first word of a header.
fn setting(h: &str, name: &str) -> Option<String> { h.split(';').skip(1).find_map(|p| { let (n, v) = p.split_once('=')?; n.trim().eq_ignore_ascii_case(name).then(|| v.trim().trim_matches('"').to_string()) }) }

fn part(head: &str, body: &[u8], deep: usize) -> Option<String> {
    let kind = header(head, "content-type").unwrap_or("text/plain".into());
    let what = kind.split(';').next().unwrap_or_default().trim().to_lowercase();
    if what.starts_with("multipart/") && deep < 8 {
        let inside: Vec<(String, String)> = parts(body, &setting(&kind, "boundary")?).into_iter().filter_map(|p| {
            let (h, b) = split(p);
            Some((header(&h, "content-type").unwrap_or_default().to_lowercase(), part(&h, b, deep + 1)?))
        }).collect();
        // The same text twice: the plain one, unless it is only a few words saying that there is another.
        if what == "multipart/alternative" { return inside.iter().filter(|p| p.1.trim().len() > 200).min_by_key(|p| !p.0.starts_with("text/plain")).or(inside.iter().max_by_key(|p| p.1.len())).map(|p| p.1.clone()) }
        return Some(inside.into_iter().map(|p| p.1).collect::<Vec<_>>().join("\n")).filter(|t| !t.is_empty());
    }
    let raw = match header(head, "content-transfer-encoding").unwrap_or_default().to_lowercase().as_str() { "base64" => base64(body), "quoted-printable" => quoted(body), _ => body.to_vec() };
    if what == "application/pdf" { return pdf::text(&raw) }
    if !what.starts_with("text/") || what == "text/calendar" { return None }
    let t = decoded(&raw, &setting(&kind, "charset").unwrap_or_default());
    Some(if what == "text/html" { plain(&t) } else { t })
}
/// Whatever is not UTF-8 is taken for the western alphabet of one byte.
fn decoded(b: &[u8], _said: &str) -> String { std::str::from_utf8(b).map(String::from).unwrap_or_else(|_| b.iter().map(|b| *b as char).collect()) }
fn base64(b: &[u8]) -> Vec<u8> {
    let (mut out, mut bits, mut n) = (vec![], 0u32, 0);
    for c in b { let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, b'=' => break, _ => continue }; bits = bits << 6 | v as u32; n += 6; if n >= 8 { n -= 8; out.push((bits >> n) as u8) } }
    out
}
fn quoted(b: &[u8]) -> Vec<u8> {
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        if b[i] != b'=' { out.push(b[i]); i += 1; continue }
        if b[i + 1..].starts_with(b"\r\n") { i += 3; continue }
        if b[i + 1..].starts_with(b"\n") { i += 2; continue }
        match b.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()) { Some(x) => { out.push(x); i += 3 } None => { out.push(b'='); i += 1 } }
    }
    out
}
/// A web page without its signs.
fn plain(t: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(t.len() / 3), t);
    while let Some(a) = rest.find('<') {
        out.push_str(&rest[..a]); rest = &rest[a..];
        let name: String = rest[1..].trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
        let end = if rest.starts_with("<!--") { "-->".to_string() } else if !rest.starts_with("</") && matches!(name.as_str(), "style" | "script" | "title") { format!("</{name}") } else { ">".to_string() };
        // Of ASCII only, so that every place in it is the same in the text.
        let found = if end.starts_with("</") { rest.to_ascii_lowercase().find(&end) } else { rest.find(&end) };
        let Some(z) = found else { rest = ""; break };
        rest = &rest[z + end.len()..];
        if end.starts_with("</") { rest = rest.split_once('>').map_or("", |r| r.1) }
        if !matches!(name.as_str(), "b" | "i" | "span" | "strong" | "em" | "a" | "font" | "u") { out.push('\n') }
    }
    out.push_str(rest);
    let mut clear = String::with_capacity(out.len()); let mut rest = out.as_str();
    while let Some(a) = rest.find('&') {
        clear.push_str(&rest[..a]); rest = &rest[a..];
        let Some(z) = rest.char_indices().take(10).find(|c| c.1 == ';').map(|c| c.0) else { clear.push('&'); rest = &rest[1..]; continue };
        let name = &rest[1..z];
        let c = match name { "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "nbsp" | "zwnj" | "shy" => Some(' '), "rarr" => Some('→'), "ndash" | "mdash" => Some('–'), "egrave" => Some('è'), "agrave" => Some('à'), "eacute" => Some('é'), "ograve" => Some('ò'), "ugrave" => Some('ù'), "igrave" => Some('ì'),
            n => n.strip_prefix('#').and_then(|n| n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok())).and_then(char::from_u32) };
        match c { Some(c) => { clear.push(c); rest = &rest[z + 1..] } None => { clear.push('&'); rest = &rest[1..] } }
    }
    clear.push_str(rest);
    // Signs of no width, with which mails fill their previews.
    clear.retain(|c| !matches!(c, '\u{200b}'..='\u{200f}' | '\u{34f}' | '\u{ad}' | '\u{feff}' | '\u{2007}'));
    clear
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_saved_email_gives_its_text_and_day() {
        let m = "From: a@example.com\r\nSubject: Your trip\r\nDate: Sat, 09 Feb 2030 10:11:12 +0100\r\nContent-Type: multipart/mixed;\r\n boundary=\"xx\"\r\n\r\n--xx\r\nContent-Type: multipart/alternative; boundary=yy\r\n\r\n--yy\r\nContent-Type: text/plain\r\n\r\nPlease look at the other part.\r\n--yy\r\nContent-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n<style>AZ9 {}</style><p>AZ=\r\n1234</p><td>1 Mar</td><td>Milan (LIN) &rarr; Lisbon (LIS)</td><p>=C3=A8 10:00&nbsp;12:10</p>\r\n--yy--\r\n--xx\r\nContent-Type: text/plain\r\nContent-Transfer-Encoding: base64\r\n\r\nQ29kZTogQUIx\r\nMkNE\r\n--xx--\r\n";
        let (t, sent) = text_of(m.as_bytes()).unwrap();
        assert_eq!(sent, Some("2030-02-09".parse().unwrap()));
        assert!(t.contains("AZ1234") && t.contains("è 10:00") && t.contains("Code: AB12CD") && !t.contains("AZ9") && !t.contains('<'), "{t}");
        let all = add::read(&t, sent.unwrap());
        assert_eq!((all.len(), all[0].date.as_str(), all[0].from.as_str(), all[0].lands.as_str(), all[0].code.as_str()), (1, "2030-03-01", "LIN", "12:10", "AB12CD"));
    }
    #[test]
    fn other_files_are_text_or_nothing() {
        assert_eq!(text_of(b"AZ1234 1 mar").unwrap().0, "AZ1234 1 mar");
        assert_eq!(text_of(b"<html><!-- <b> --><b>AZ</b>1234 &#8364;</html>").unwrap().0.trim(), "AZ1234 €");
        assert!(text_of(b"\x89PNG\0\0").is_none());
        // Broken ones do no harm.
        for m in ["<", "&", "&#;", "<style>", "From: a\nDate: x\nContent-Type: multipart/mixed; boundary=a\n\n--a", "=", "From: a\nSubject: b\nContent-Transfer-Encoding: quoted-printable\n\nx=\u{e8}="] { let _ = text_of(m.as_bytes()); }
    }
}
