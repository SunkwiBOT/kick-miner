use std::borrow::Cow;

use reqwest::multipart::{Form, Part};
use reqwest::{Response, StatusCode};
use serde::Serialize;
use serde_json::{json, Value};
use url::Url;

use super::clip::{clip, clip_line, LineTarget};
use super::format::{Line, Mark, Mention, Style};
use super::{
    channel_name, retry_after_header, seconds, Answer, Context, Error, Layout, Notice, Result,
    Shared, TelegramSettings,
};
use crate::requests::RequestKind;

const CAPTION_MAX: usize = 1024;
const MESSAGE_MAX: usize = 4096;
// ! The kit's own bounds, so one long name or title never fills a message.
const NAME_MAX: usize = 64;
const HEADING_MAX: usize = 256;
const CATEGORY_MAX: usize = 128;

const SEND_PHOTO: &str = "sendPhoto";
const SEND_MESSAGE: &str = "sendMessage";

// ! Shared with `Notifier::validate`, which runs it before the
// rate-limit gate: an obviously wrong token does not cost a test slot.
pub(super) fn validate_bot_token(token: &str) -> Result<()> {
    if token.trim().is_empty() || !token.trim().contains(':') {
        Err(Error::failed("Telegram bot token looks invalid"))
    } else {
        Ok(())
    }
}

pub(super) async fn send<K: RequestKind>(
    shared: &Shared<K>,
    settings: &TelegramSettings,
    notice: &Notice,
) -> Result<Answer> {
    let account = notice.account();
    let token = settings.bot_token.trim();

    validate_bot_token(token)?;

    let chat_id = settings.chat_id.trim();

    if let Some(photo) = photo(shared, notice) {
        let caption = text(shared, notice, CAPTION_MAX);
        let request = shared
            .client
            .post(method(&shared.endpoints.telegram, token, SEND_PHOTO));
        let request = match shared.test_picture(photo) {
            Some((name, bytes)) => {
                let part = Part::bytes(bytes)
                    .file_name(name)
                    .mime_str("image/png")
                    .map_err(|e| Error::failed(e.to_string()))?;

                request.multipart(
                    Form::new()
                        .text("chat_id", chat_id.to_owned())
                        .text("caption", caption)
                        .text("parse_mode", "HTML")
                        .part("photo", part),
                )
            }
            None => request.json(&json!({
                "chat_id": chat_id,
                "photo": photo,
                "caption": caption,
                "parse_mode": "HTML",
            })),
        };
        let response = shared
            .requests
            .start(
                shared.kinds.telegram,
                target(&shared.endpoints.telegram, SEND_PHOTO),
            )
            .account(account)
            .expecting(&[StatusCode::BAD_REQUEST])
            .send(request)
            .await?;

        // ! A picture Telegram cannot fetch answers 400: the text still goes out.
        if response.status() != StatusCode::BAD_REQUEST {
            return Ok(answer(response).await);
        }
    }

    let body = json!({
        "chat_id": chat_id,
        "text": text(shared, notice, MESSAGE_MAX),
        "parse_mode": "HTML",
        "link_preview_options": {"is_disabled": true},
    });
    let response = shared
        .requests
        .start(
            shared.kinds.telegram,
            target(&shared.endpoints.telegram, SEND_MESSAGE),
        )
        .account(account)
        .send(
            shared
                .client
                .post(method(&shared.endpoints.telegram, token, SEND_MESSAGE))
                .json(&body),
        )
        .await?;

    Ok(answer(response).await)
}

// ! The Bot API URL holds the token: never log it.
fn method(base: &str, token: &str, name: &str) -> String {
    format!("{base}/bot{token}/{name}")
}

fn target(base: &str, name: &str) -> String {
    let host = Url::parse(base)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_default();

    format!("{host}/{name}")
}

async fn answer(response: Response) -> Answer {
    let status = response.status();

    if status != StatusCode::TOO_MANY_REQUESTS {
        return Answer::of(status);
    }

    let header = retry_after_header(&response);
    let body = response.json::<Value>().await.ok();
    let retry_after = body
        .as_ref()
        .and_then(|body| body["parameters"]["retry_after"].as_f64())
        .and_then(|after| seconds(&after.to_string()))
        .or(header);

    Answer {
        status,
        retry_after,
        pause: None,
    }
}

// ! The message as the bot sends it, and as the settings page previews it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "TelegramMessageType"))]
pub struct TelegramMessage {
    // ! With a photo, the text is its caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub photo: Option<String>,
    pub text: String,
}

pub(super) fn message<K: RequestKind>(shared: &Shared<K>, notice: &Notice) -> TelegramMessage {
    let photo = photo(shared, notice);
    let max = if photo.is_some() {
        CAPTION_MAX
    } else {
        MESSAGE_MAX
    };

    TelegramMessage {
        photo: photo.map(str::to_owned),
        text: text(shared, notice, max),
    }
}

// ! A line shows its picture only when the user asked for one.
fn photo<'a, K: RequestKind>(shared: &Shared<K>, notice: &'a Notice) -> Option<&'a str> {
    match &notice.layout {
        Layout::Full => shared.picture(&notice.context),
        Layout::Line { image: true, .. } => shared.picture(&notice.context),
        Layout::Line { image: false, .. } => None,
    }
}

struct TelegramLine<'a, K: RequestKind> {
    shared: &'a Shared<K>,
    context: &'a Context,
}

impl<K: RequestKind> LineTarget for TelegramLine<'_, K> {
    fn units(&self, written: &str) -> usize {
        visible_units(written)
    }

    fn text(&self, part: &str, _code: Option<Style>, room: usize) -> (String, bool) {
        escape_clip(part, room)
    }

    fn channel(&self, code: bool, link: bool) -> String {
        let Some(name) = channel_name(self.context) else {
            return String::new();
        };
        let name = escape_within(name, NAME_MAX);

        match self.shared.channel_url(self.context) {
            Some(url) if !code && !link => format!("<a href=\"{}\">{name}</a>", escape(&url)),
            _ => name,
        }
    }

    // ! Discord's alone: here it reads as typed.
    fn mention(&self, mention: &Mention) -> String {
        escape(&mention.to_string())
    }

    fn open<'a>(&self, mark: &'a Mark) -> Cow<'a, str> {
        Cow::Borrowed(match mark {
            Mark::Style(Style::Bold) => "<b>",
            Mark::Style(Style::Italic) => "<i>",
            Mark::Style(Style::Underline) => "<u>",
            Mark::Style(Style::Strike) => "<s>",
            Mark::Style(Style::Code) => "<code>",
            Mark::Style(Style::CodeBlock) => "<pre>",
            Mark::Style(Style::Spoiler) => "<tg-spoiler>",
            Mark::Link(url) => return Cow::Owned(format!("<a href=\"{}\">", escape(url))),
        })
    }

    fn close<'a>(&self, mark: &'a Mark) -> Cow<'a, str> {
        Cow::Borrowed(match mark {
            Mark::Style(Style::Bold) => "</b>",
            Mark::Style(Style::Italic) => "</i>",
            Mark::Style(Style::Underline) => "</u>",
            Mark::Style(Style::Strike) => "</s>",
            Mark::Style(Style::Code) => "</code>",
            Mark::Style(Style::CodeBlock) => "</pre>",
            Mark::Style(Style::Spoiler) => "</tg-spoiler>",
            Mark::Link(_) => "</a>",
        })
    }
}

// ! No signature on a line: the user chose one line.
fn line_text<K: RequestKind>(
    shared: &Shared<K>,
    notice: &Notice,
    line: &Line,
    max: usize,
) -> String {
    let target = TelegramLine {
        shared,
        context: &notice.context,
    };

    clip_line(&notice.shown_line(line), max, &target)
}

fn text<K: RequestKind>(shared: &Shared<K>, notice: &Notice, max: usize) -> String {
    if let Layout::Line { line, .. } = &notice.layout {
        return line_text(shared, notice, line, max);
    }

    // ! The event's sentence names its account itself: the kind follows it alone.
    // ! The title links to the event's own page (a drop's game, a badge, a
    // reward campaign) when it is about one, like the embed's title on Discord.
    let title = escape_within(&notice.title, HEADING_MAX);
    let title = match notice.page_url.as_deref() {
        Some(url) => format!("<a href=\"{}\">{title}</a>", escape(url)),
        None => title,
    };
    let mut head = format!("<b>{title}</b>\n{}", escape(&notice.label));

    if let Some(lead) = notice.lead.as_deref() {
        head.push_str(&format!("\n<b>{}</b>", escape_within(lead, HEADING_MAX)));
    }

    if let Some(fact) = &notice.context.fact {
        let fact = format!("{} {}", fact.name, fact.value);

        head.push_str(&format!("\n{}", escape_within(&fact, HEADING_MAX)));
    }

    let place = place(shared, notice);
    let signature = signature(shared);
    let mut used = visible_units(&head)
        + place.as_deref().map_or(0, |place| visible_units(place) + 1)
        + visible_units(&signature)
        + 1;
    let mut text = head;

    if let Some(detail) = notice.detail.as_deref().filter(|d| !d.is_empty()) {
        let room = max.saturating_sub(used + 1);

        if room > 1 {
            let detail = escape_within(detail, room);

            used += visible_units(&detail) + 1;
            text.push('\n');
            text.push_str(&detail);
        }
    }

    // ! In a `<pre>` block every character shows as typed: escaped, a tag in it is only text.
    if let Some(quote) = notice.quote.as_deref().filter(|q| !q.is_empty()) {
        let room = max.saturating_sub(used + 1);

        if room > 1 {
            text.push_str(&format!("\n<pre>{}</pre>", escape_within(quote, room)));
        }
    }

    if let Some(place) = place {
        text.push('\n');
        text.push_str(&place);
    }

    text.push('\n');
    text.push_str(&signature);

    text
}

fn signature<K: RequestKind>(shared: &Shared<K>) -> String {
    format!(
        "<a href=\"{}\">{}</a>",
        escape(shared.app.repository_url),
        escape(&shared.app.signature())
    )
}

fn place<K: RequestKind>(shared: &Shared<K>, notice: &Notice) -> Option<String> {
    let context = &notice.context;
    let category = context
        .category
        .as_deref()
        .filter(|category| !category.is_empty())
        .map(|category| {
            let name = escape_within(category, CATEGORY_MAX);

            match shared.category_url(context) {
                Some(url) => format!("<a href=\"{}\">{name}</a>", escape(&url)),
                None => name,
            }
        });
    let channel = channel_name(context).map(|name| {
        let name = escape_within(name, NAME_MAX);
        let shown = match shared.channel_url(context) {
            Some(url) => format!("<a href=\"{}\">{name}</a>", escape(&url)),
            None => name,
        };

        shared.text(
            notice.language,
            "notify_streamer_line",
            &[("channel", &shown)],
        )
    });
    let lines: Vec<String> = [category, channel].into_iter().flatten().collect();

    (!lines.is_empty()).then(|| lines.join("\n"))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn entity(ch: char) -> Option<&'static str> {
    match ch {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '"' => Some("&quot;"),
        _ => None,
    }
}

// ! What Telegram counts against its limits: the text it shows once the HTML is parsed, a tag
// nothing and an entity its one character. Only this module's own HTML comes here: a `>` or a
// `;` inside a tag or an entity is always escaped.
fn visible(html: &str) -> impl Iterator<Item = char> + '_ {
    let mut chars = html.chars();

    std::iter::from_fn(move || loop {
        match chars.next()? {
            '<' => {
                chars.by_ref().find(|ch| *ch == '>');
            }
            '&' => {
                chars.by_ref().find(|ch| *ch == ';');

                return Some('&');
            }
            ch => return Some(ch),
        }
    })
}

fn visible_units(html: &str) -> usize {
    visible(html).map(char::len_utf16).sum()
}

// ! Escapes and clips in one pass, so a cut never separates an entity from its character; an
// entity counts as the one character Telegram shows.
fn escape_clip(text: &str, max: usize) -> (String, bool) {
    clip(
        text.chars(),
        max,
        |ch| ch.len_utf16(),
        |escaped, ch| match entity(*ch) {
            Some(entity) => escaped.push_str(entity),
            None => escaped.push(*ch),
        },
    )
}

fn escape_within(text: &str, max: usize) -> String {
    escape_clip(text, max).0
}
