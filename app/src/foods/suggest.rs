//! Sending a food to Tiffin. A food with a barcode, typed in or read from a photo of its label, can be sent so it may go
//! into the food list everyone gets (`data/products.tsv`). What may be sent, and what makes a food refused, is decided here
//! once: the apps send from [`send`], the web page posts what [`payload`] built (tiffin-helper's `POST /suggest`).

use std::time::Duration;

use serde::Serialize;

use super::off::gtin_ok;
use super::products::canonical;
use crate::model::{MyFood, Nutrients, APP_VERSION};

/// Where a food is sent: the helper keeps it for the owner to look over, and nothing is added to anyone's list by it.
pub const SUGGEST_URL: &str = "https://helper.tiffin.fyi/suggest";

/// Longest name and serving sent; the helper refuses more.
pub const NAME_MAX: usize = 120;
pub const SERVING_MAX: usize = 60;
/// Heaviest serving sent, in grams; the helper refuses more.
pub const SERVING_G_MAX: f32 = 5000.0;

const NOT_YOURS: &str = "Only a food you typed in or read from a photo of its label can be sent.";
const NO_BARCODE: &str = "Only a food with a barcode that adds up can be sent.";
const UNLIKELY: &str = "Those numbers don't look right for one serving, so they weren't sent. Check them against the label.";
const TOO_LONG: &str = "The name or the serving is too long to send.";

/// May this food's numbers be given to everyone? Only a person's own: typed in, or read from their photo of the label.
/// What Open Food Facts or a product page said isn't theirs to give (Open Food Facts' licence asks for the same terms back),
/// and a product Tiffin already ships is there.
pub fn sendable(f: &MyFood) -> bool {
    let s = f.source.trim();
    s.is_empty() || s.starts_with("Photo of the label")
}

/// What is sent for one food, and nothing else: no id, aliases, source or contact. A number the label didn't give is left out.
#[derive(Serialize)]
struct Suggestion<'a> {
    v: u8,
    code: String,
    name: &'a str,
    serving: &'a str,
    serving_g: f32,
    #[serde(flatten)]
    per_serving: &'a Nutrients,
    app: &'a str,
}

/// The JSON to send for `f`, or the sentence that says why it can't be sent.
pub fn payload(f: &MyFood) -> Result<String, String> {
    if !sendable(f) {
        return Err(NOT_YOURS.into());
    }
    let code = f.barcode.trim();
    if !gtin_ok(code) {
        return Err(NO_BARCODE.into());
    }
    super::check_food(f).map_err(|p| p.message.to_string())?;
    let p = super::preview(f);
    if p.heavy || p.dense || f.serving_g > SERVING_G_MAX {
        return Err(UNLIKELY.into());
    }
    let (name, serving) = (f.name.trim(), f.serving.trim());
    let bad = |s: &str, max: usize| s.chars().count() > max || s.chars().any(char::is_control);
    if bad(name, NAME_MAX) || bad(serving, SERVING_MAX) {
        return Err(TOO_LONG.into());
    }
    serde_json::to_string(&Suggestion { v: 1, code: canonical(code), name, serving, serving_g: f.serving_g, per_serving: &f.per_serving, app: APP_VERSION }).map_err(|e| e.to_string())
}

/// Post a payload to the helper: one request, 8 s, no redirects. How it went, as the word the page reads:
/// `sent`, `offline`, `busy` (the helper asked to wait) or `slow` (anything else).
pub fn send(body: &str) -> &'static str {
    send_to(SUGGEST_URL, body)
}

fn send_to(url: &str, body: &str) -> &'static str {
    let Ok(agent) = crate::importer::secure_agent() else { return "slow" };
    let agent = agent.timeout(Duration::from_secs(8)).redirects(0).build();
    // text/plain, so the browser's version of this post needs no preflight; the User-Agent names the app and nobody
    let req = agent.post(url).set("User-Agent", &format!("Tiffin/{APP_VERSION}")).set("Content-Type", "text/plain;charset=UTF-8");
    match req.send_string(body) {
        Ok(r) if (200..300).contains(&r.status()) => "sent",
        Ok(_) => "slow",
        Err(ureq::Error::Status(429 | 503, _)) => "busy",
        Err(ureq::Error::Transport(t)) if matches!(t.kind(), ureq::ErrorKind::Dns | ureq::ErrorKind::ConnectionFailed) => "offline",
        Err(_) => "slow",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn tofu() -> MyFood {
        MyFood {
            id: 7,
            name: "Sunrise tofu".into(),
            aliases: "secret alias".into(),
            serving: "1/5 block".into(),
            serving_g: 85.0,
            serving_ml: 80.0,
            per_serving: Nutrients { calories: Some(90.0), protein_g: Some(10.0), carbs_g: Some(2.0), fat_g: Some(5.0), fiber_g: Some(1.0), sugar_g: None, sodium_mg: Some(10.0) },
            source: "Photo of the label (tofu.jpg)".into(),
            barcode: "196633823717".into(),
            modified: 123,
            ..Default::default()
        }
    }

    #[test]
    fn only_your_own_numbers_may_be_sent() {
        for (source, ok) in [
            ("", true),
            ("Photo of the label (tofu.jpg)", true),
            ("Open Food Facts, barcode 196633823717", false),
            ("Open Food Facts, product 196633823717", false),
            ("Product page (example.com)", false),
            ("Tiffin, product 0196633823717", false),
        ] {
            assert_eq!(sendable(&MyFood { source: source.into(), ..tofu() }), ok, "{source:?}");
            assert_eq!(payload(&MyFood { source: source.into(), ..tofu() }).is_ok(), ok, "{source:?}");
        }
    }

    #[test]
    fn the_payload_is_the_label_numbers_and_nothing_more() {
        let json = payload(&tofu()).unwrap();
        let v: Value = serde_json::from_str(&json).unwrap();
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort();
        // an unknown number (sugar) is left out, and nothing else about the food or the person goes
        assert_eq!(keys, ["app", "calories", "carbs_g", "code", "fat_g", "fiber_g", "name", "protein_g", "serving", "serving_g", "sodium_mg", "v"]);
        assert_eq!((v["code"].as_str(), v["name"].as_str(), v["serving"].as_str(), v["serving_g"].as_f64(), v["v"].as_i64()), (Some("0196633823717"), Some("Sunrise tofu"), Some("1/5 block"), Some(85.0), Some(1)));
        assert_eq!(v["app"].as_str(), Some(APP_VERSION));
        assert!(!json.contains("alias") && !json.contains("secret") && !json.contains("tofu.jpg"), "{json}");
        // numbers come out as typed, not as an f32 widened to 17 digits
        let typed = MyFood { per_serving: Nutrients { protein_g: Some(10.4), ..tofu().per_serving }, ..tofu() };
        assert!(payload(&typed).unwrap().contains("\"protein_g\":10.4,"));
    }

    #[test]
    fn a_food_that_cant_be_sent_says_why() {
        let refused = |f: MyFood| payload(&f).unwrap_err();
        assert_eq!(refused(MyFood { barcode: String::new(), ..tofu() }), NO_BARCODE);
        assert_eq!(refused(MyFood { barcode: "196633823718".into(), ..tofu() }), NO_BARCODE);
        assert_eq!(refused(MyFood { per_serving: Nutrients { calories: None, ..tofu().per_serving }, ..tofu() }), "Enter the calories for one serving.");
        assert_eq!(refused(MyFood { serving_g: 0.0, ..tofu() }), "Enter the serving weight in grams, from the label.");
        // protein, carbs and fat can't outweigh the serving, and nothing has more than 900 kcal in 100 g
        assert_eq!(refused(MyFood { per_serving: Nutrients { protein_g: Some(90.0), ..tofu().per_serving }, ..tofu() }), UNLIKELY);
        assert_eq!(refused(MyFood { per_serving: Nutrients { calories: Some(900.0), ..tofu().per_serving }, ..tofu() }), UNLIKELY);
        assert_eq!(refused(MyFood { serving_g: 6000.0, per_serving: Nutrients { calories: Some(90.0), ..Default::default() }, ..tofu() }), UNLIKELY);
        assert_eq!(refused(MyFood { name: "x".repeat(NAME_MAX + 1), ..tofu() }), TOO_LONG);
        assert_eq!(refused(MyFood { name: "Tofu\nX-Evil: 1".into(), ..tofu() }), TOO_LONG);
        assert_eq!(refused(MyFood { serving: "y".repeat(SERVING_MAX + 1), ..tofu() }), TOO_LONG);
        // the longest allowed still goes
        assert!(payload(&MyFood { name: "x".repeat(NAME_MAX), serving: "y".repeat(SERVING_MAX), ..tofu() }).is_ok());
    }

    /// A one-request HTTP server on this machine: answers `status` and hands back the request line, headers and body it got.
    #[cfg(feature = "native")]
    fn serve(status: &'static str) -> (String, std::thread::JoinHandle<(String, Vec<String>, String)>) {
        use std::io::{BufRead, BufReader, Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/suggest", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut conn, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(conn.try_clone().unwrap());
            let mut request = String::new();
            reader.read_line(&mut request).unwrap();
            let mut headers = vec![];
            loop {
                let mut l = String::new();
                reader.read_line(&mut l).unwrap();
                if l.trim().is_empty() {
                    break;
                }
                headers.push(l.trim().to_string());
            }
            let len = headers.iter().find_map(|h| h.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap())).unwrap_or(0);
            let mut body = vec![0; len];
            reader.read_exact(&mut body).unwrap();
            write!(conn, "HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
            (request.trim().to_string(), headers, String::from_utf8(body).unwrap())
        });
        (url, server)
    }

    /// PRIV-02 for this request: the payload, the app's name and version, and nothing that names the person.
    #[test]
    #[cfg(feature = "native")] // talks to a local server through the real client
    fn a_send_posts_only_the_payload() {
        let body = payload(&tofu()).unwrap();
        let (url, server) = serve("200 OK");
        assert_eq!(send_to(&url, &body), "sent");
        let (request, headers, got) = server.join().unwrap();
        assert!(request.starts_with("POST /suggest HTTP/1."), "{request}");
        assert_eq!(got, body);
        assert!(headers.contains(&format!("User-Agent: Tiffin/{APP_VERSION}")), "{headers:?}");
        assert!(headers.iter().any(|h| h.to_lowercase().starts_with("content-type: text/plain")), "{headers:?}");
        let names: Vec<String> = headers.iter().map(|h| h.split(':').next().unwrap_or("").to_lowercase()).collect();
        for private in ["cookie", "authorization", "referer", "origin"] {
            assert!(!names.iter().any(|n| n == private), "{private} in {headers:?}");
        }
        assert!(!headers.iter().any(|h| h.contains('@')), "{headers:?}");
    }

    #[test]
    #[cfg(feature = "native")] // talks to a local server through the real client
    fn a_send_says_how_it_went() {
        for (status, word) in [("200 OK", "sent"), ("204 No Content", "sent"), ("429 Too Many Requests", "busy"), ("503 Service Unavailable", "busy"), ("400 Bad Request", "slow"), ("500 Internal Server Error", "slow"), ("302 Found", "slow")] {
            let (url, server) = serve(status);
            assert_eq!(send_to(&url, "{}"), word, "{status}");
            server.join().unwrap();
        }
        // nothing listening: offline
        let gone = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            format!("http://{}/suggest", l.local_addr().unwrap())
        };
        assert_eq!(send_to(&gone, "{}"), "offline");
    }
}
