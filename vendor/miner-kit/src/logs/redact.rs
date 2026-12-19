use std::borrow::Cow;
use std::io::{self, Write};

use regex::{Regex, RegexSet};
use tracing_subscriber::fmt::MakeWriter;

// ! Pattern and replacement: `$1`-style groups are kept from the match.
pub type Rule = (&'static str, &'static str);

const BASE: [Rule; 6] = [
    (r"(?i)(oauth|bearer)\s+[a-z0-9_-]{20,}", "$1 [redacted]"),
    (
        r"(?i)(token|sig|signature|auth_token|access_token|refresh_token|device_code)=([^&;\s\x22']+)",
        "$1=[redacted]",
    ),
    (
        r"(?i)\x22(access_token|refresh_token|auth_token|device_code|token|sig)\x22\s*:\s*\x22[^\x22]*\x22",
        "\"$1\":\"[redacted]\"",
    ),
    (
        r"(?i)(socks4a?|socks5h?|https?)://([^:/@\s]*):(\S+)@",
        "$1://$2:[redacted]@",
    ),
    (
        r"(?i)(discord(?:app)?\.com/api/webhooks/)[0-9]+/[A-Za-z0-9_-]+",
        "$1[redacted]",
    ),
    (r"\bbot[0-9]+:[A-Za-z0-9_-]+", "bot[redacted]"),
];

// ! The kit's own secrets (local API tokens, webhook signing secrets,
// account tokens): base64 or base64url after a known prefix, whose
// `_`, `-`, `+`, `/` or `=` break the long-word rule.
const OWN_PREFIXES: [&str; 4] = [
    crate::local_api::LOCAL_TOKEN_PREFIX,
    crate::local_api::webhooks::SECRET_PREFIX,
    crate::account::ACCESS_TOKEN_PREFIX,
    crate::account::REFRESH_TOKEN_PREFIX,
];

const LONG_WORD: &str = r"\b[A-Za-z0-9_-]{30,}\b";

enum Replacement {
    Template(&'static str),
    LongWord,
}

// ! The rules every line written by an app goes through: the shared ones,
// the app's own (its platform's token shapes), then any word long enough to
// be a key. Applied in that order, each on the previous one's output.
pub struct Redactor {
    set: RegexSet,
    patterns: Vec<(Regex, Replacement)>,
}

impl Redactor {
    pub fn new(app_rules: &[Rule]) -> Self {
        let own = format!(
            r"\b({})[A-Za-z0-9_+/=-]+",
            OWN_PREFIXES.map(regex::escape).join("|")
        );
        let mut sources: Vec<(String, Replacement)> = BASE
            .iter()
            .map(|(pattern, with)| ((*pattern).to_owned(), Replacement::Template(with)))
            .collect();

        sources.push((own, Replacement::Template("${1}[redacted]")));
        sources.extend(
            app_rules
                .iter()
                .map(|(pattern, with)| ((*pattern).to_owned(), Replacement::Template(with))),
        );
        sources.push((LONG_WORD.to_owned(), Replacement::LongWord));

        Self {
            set: RegexSet::new(sources.iter().map(|(pattern, _)| pattern))
                .expect("the redaction rules are valid patterns"),
            patterns: sources
                .into_iter()
                .map(|(pattern, with)| {
                    (
                        Regex::new(&pattern).expect("the redaction rules are valid patterns"),
                        with,
                    )
                })
                .collect(),
        }
    }

    pub fn redact<'a>(&self, text: &'a str) -> Cow<'a, str> {
        let mut out = Cow::Borrowed(text);

        for index in self.set.matches(text).iter() {
            let (pattern, with) = &self.patterns[index];
            let replaced = match with {
                Replacement::Template(template) => pattern.replace_all(&out, *template),
                Replacement::LongWord => pattern.replace_all(&out, |found: &regex::Captures| {
                    if camel_case(&found[0]) {
                        found[0].to_owned()
                    } else {
                        "[redacted]".to_owned()
                    }
                }),
            };

            if let Cow::Owned(changed) = replaced {
                out = Cow::Owned(changed);
            }
        }

        out
    }
}

// ! API operation names run past 30 letters too
// ("VideoPlayerStreamInfoOverlayChannel"): a CamelCase word is no secret.
fn camel_case(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_uppercase())
        && word
            .split(|c: char| c.is_ascii_uppercase())
            .skip(1)
            .all(|part| part.len() >= 2 && part.bytes().all(|b| b.is_ascii_lowercase()))
}

// ! Where the second and next lines of one entry start: only an entry's own first
// line starts at the margin, so a line break inside a value (a stream title, a
// chat line, a name) never starts what reads as another entry.
const CONTINUATION: &str = "\n  ";

// ! One event as one entry, its final line break kept: every other CR, LF or CRLF
// becomes a continuation line.
pub(crate) fn one_entry(text: &str) -> Cow<'_, str> {
    let body = text.strip_suffix('\n').unwrap_or(text);

    if !body.contains(['\n', '\r']) {
        return Cow::Borrowed(text);
    }

    let mut entry = String::with_capacity(text.len() + CONTINUATION.len() * 2);
    let mut chars = body.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                chars.next_if_eq(&'\n');
                entry.push_str(CONTINUATION);
            }
            '\n' => entry.push_str(CONTINUATION),
            ch => entry.push(ch),
        }
    }

    if body.len() < text.len() {
        entry.push('\n');
    }

    Cow::Owned(entry)
}

pub struct Redacted<M> {
    inner: M,
    redactor: &'static Redactor,
}

impl<M> Redacted<M> {
    pub fn new(inner: M, redactor: &'static Redactor) -> Self {
        Self { inner, redactor }
    }
}

impl<'a, M: MakeWriter<'a>> MakeWriter<'a> for Redacted<M> {
    type Writer = RedactedLine<M::Writer>;

    fn make_writer(&'a self) -> Self::Writer {
        RedactedLine {
            inner: self.inner.make_writer(),
            redactor: self.redactor,
            buffer: Vec::new(),
        }
    }
}

pub struct RedactedLine<W: Write> {
    inner: W,
    redactor: &'static Redactor,
    buffer: Vec<u8>,
}

impl<W: Write> RedactedLine<W> {
    fn emit(&mut self) -> io::Result<()> {
        if self.buffer.is_empty() {
            return Ok(());
        }

        let line = String::from_utf8_lossy(&self.buffer);
        let redacted = self.redactor.redact(&line);
        let written = self.inner.write_all(one_entry(&redacted).as_bytes());

        self.buffer.clear();
        written
    }
}

impl<W: Write> Write for RedactedLine<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.buffer.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.emit()?;
        self.inner.flush()
    }
}

impl<W: Write> Drop for RedactedLine<W> {
    fn drop(&mut self) {
        let _ = self.emit();
    }
}
