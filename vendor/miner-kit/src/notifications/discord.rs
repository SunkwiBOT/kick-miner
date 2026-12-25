use std::borrow::Cow;
use std::time::Duration;

use reqwest::header::HeaderMap;
use reqwest::multipart::{Form, Part};
use reqwest::{Response, StatusCode};
use serde::Serialize;
use serde_json::{json, Value};
use url::Url;

use super::clip::{clip, clip_line, clip_text, LineTarget};
use super::format::{Line, Mark, Mention, Style};
use super::{
    channel_name, heading, retry_after_header, seconds, Answer, Context, DiscordSettings, Error,
    Layout, Notice, Result, Shared, ATTACHMENT_SCHEME,
};
use crate::requests::RequestKind;
use crate::sync::read_locked;

type AttachmentType = (&'static str, &'static [u8]);

pub const EMBEDS_MAX: usize = 10;
const MESSAGE_TEXT_MAX: usize = 6000;
const TITLE_MAX: usize = 256;
const AUTHOR_NAME_MAX: usize = 256;
const FIELD_VALUE_MAX: usize = 1024;
// ! Inside a code block, Discord reads neither `\`` nor a fence longer than three: a run of
// three backticks or more gets this invisible space after each one, so it can never close it.
const FENCE_BREAK: char = '\u{200b}';
const FENCE_RUN_MIN: usize = 3;
const CODE_BLOCK_OPEN: &str = "```\n";
const CODE_BLOCK_CLOSE: &str = "\n```";
// ! A channel's name, wherever it shows: one long name never fills a field or a line.
const CHANNEL_NAME_MAX: usize = 256;
const DESCRIPTION_MAX: usize = 4096;
const FOOTER_MAX: usize = 2048;
const USERNAME_MAX: usize = 80;
// ! Their text stays within a message's 2000 characters.
const MENTIONS_MAX: usize = 80;
const USERNAME_REFUSED: [&str; 6] = ["discord", "clyde", "@", "#", ":", "```"];
const USERNAME_REFUSED_ALONE: [&str; 2] = ["everyone", "here"];
const WEBHOOKS_PATH: &str = "/api/webhooks";
const RATE_LIMIT_REMAINING: &str = "x-ratelimit-remaining";
const RATE_LIMIT_RESET_AFTER: &str = "x-ratelimit-reset-after";

const MARKDOWN: [char; 12] = ['\\', '*', '_', '~', '`', '|', '>', '<', '[', ']', '(', ')'];

const MARKDOWN_LINE_START: [char; 2] = ['#', '-'];

// ! Shared with `Notifier::validate`, which runs it before the
// rate-limit gate: a malformed URL does not cost a test slot.
pub(super) fn validate_webhook_url<K: RequestKind>(shared: &Shared<K>, url: &str) -> Result<()> {
    if shared
        .endpoints
        .discord
        .iter()
        .any(|prefix| url.starts_with(prefix))
    {
        Ok(())
    } else {
        Err(Error::failed(
            "Discord webhook URL must start with https://discord.com/api/webhooks/",
        ))
    }
}

pub(super) async fn send<K: RequestKind>(
    shared: &Shared<K>,
    settings: &DiscordSettings,
    notices: &[Notice],
) -> Result<Answer> {
    let url = settings.webhook_url.trim();

    validate_webhook_url(shared, url)?;

    let mut attachment = None;
    let payload = payload(shared, settings.identity, notices, &mut attachment);
    let request = match attachment {
        None => shared.client.post(url).json(&payload),
        Some((name, bytes)) => {
            let part = Part::bytes(bytes)
                .file_name(name)
                .mime_str("image/png")
                .map_err(|e| Error::failed(e.to_string()))?;
            let form = Form::new()
                .text("payload_json", payload.to_string())
                .part("files[0]", part);

            shared.client.post(url).multipart(form)
        }
    };
    let response = shared
        .requests
        .start(shared.kinds.discord, target(url))
        .account(common_account(notices))
        .send(request)
        .await?;

    Ok(answer(response).await)
}

fn target(url: &str) -> String {
    let host = Url::parse(url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_default();

    format!("{host}{WEBHOOKS_PATH}")
}

pub(super) fn common_account(notices: &[Notice]) -> Option<&str> {
    let first = notices.first()?.account_id.as_str();

    notices
        .iter()
        .all(|notice| notice.account_id == first)
        .then_some(first)
        .filter(|id| !id.is_empty())
}

// ! A message the webhook's bucket used up must wait for the bucket to fill
// again, or the next one is refused with 429.
fn pause(headers: &HeaderMap) -> Option<Duration> {
    let text = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());

    if text(RATE_LIMIT_REMAINING)?.trim() != "0" {
        return None;
    }

    seconds(text(RATE_LIMIT_RESET_AFTER)?)
}

async fn answer(response: Response) -> Answer {
    let status = response.status();
    let pause = pause(response.headers());

    if status != StatusCode::TOO_MANY_REQUESTS {
        return Answer {
            status,
            retry_after: None,
            pause,
        };
    }

    let header = retry_after_header(&response);
    let body = response.json::<Value>().await.ok();
    let retry_after = body
        .as_ref()
        .and_then(|body| body["retry_after"].as_f64())
        .and_then(|after| seconds(&after.to_string()))
        .or(header);

    Answer {
        status,
        retry_after,
        pause,
    }
}

// ! Discord pings from a message's own text only, never from its embeds: the mentions of the user's
// own lines, each once however many notices the message groups.
fn mentions(notices: &[Notice]) -> Vec<&Mention> {
    let mut called: Vec<&Mention> = Vec::new();

    for notice in notices {
        let line = match &notice.layout {
            Layout::Line { line, .. } => Some(line),
            Layout::Full => None,
        };

        for mention in notice
            .mentions
            .iter()
            .chain(line.into_iter().flat_map(Line::mentions))
        {
            if !called.contains(&mention) && called.len() < MENTIONS_MAX {
                called.push(mention);
            }
        }
    }

    called
}

pub(super) fn content(notices: &[Notice]) -> Option<String> {
    let called = mentions(notices);

    (!called.is_empty()).then(|| {
        called
            .iter()
            .map(|mention| mention.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    })
}

// ! Names and chat messages come from other people: only what the user's own line calls may ping,
// whatever the rest of the text holds.
fn allowed_mentions(called: &[&Mention]) -> Value {
    let ids = |id: fn(&Mention) -> Option<&str>| -> Vec<&str> {
        called.iter().filter_map(|mention| id(mention)).collect()
    };
    let everyone = called
        .iter()
        .any(|mention| matches!(mention, Mention::Everyone | Mention::Here));
    let parse: &[&str] = if everyone { &["everyone"] } else { &[] };

    json!({
        "parse": parse,
        "roles": ids(|mention| match mention {
            Mention::Role(id) => Some(id),
            _ => None,
        }),
        "users": ids(|mention| match mention {
            Mention::User(id) => Some(id),
            _ => None,
        }),
    })
}

// ! One message speaks for one author.
pub(super) fn payload<K: RequestKind>(
    shared: &Shared<K>,
    identity: bool,
    notices: &[Notice],
    attachment: &mut Option<AttachmentType>,
) -> Value {
    let author = author(shared, notices.first(), identity);
    let mut payload = json!({
        "username": author.name,
        "embeds": embeds(shared, notices, attachment),
        "allowed_mentions": allowed_mentions(&mentions(notices)),
    });

    if let Some(content) = content(notices) {
        payload["content"] = Value::String(content);
    }

    if let Some(avatar) = author.avatar {
        payload["avatar_url"] = Value::String(avatar);
    }

    payload
}

fn embeds<K: RequestKind>(
    shared: &Shared<K>,
    notices: &[Notice],
    attachment: &mut Option<AttachmentType>,
) -> Vec<Embed> {
    let mut embeds: Vec<Embed> = notices
        .iter()
        .map(|notice| embed(shared, notice, attachment))
        .collect();

    if notices.len() > 1 {
        distinguish(&mut embeds, notices);
    }

    embeds
}

// ! In a grouped message the app's heading (its logo, name and address) leads the first full
// embed only; each title, its own sentence, already tells its account apart: except two claims
// alike, which share one title: each later one past the first takes a number.
fn distinguish(embeds: &mut [Embed], notices: &[Notice]) {
    let mut headed = false;
    let mut titles: Vec<String> = Vec::new();

    for (embed, notice) in embeds.iter_mut().zip(notices) {
        if notice.layout != Layout::Full {
            continue;
        }

        if headed {
            embed.author = None;
        }

        headed = true;

        if let Some(title) = embed.title.clone() {
            let count = titles.iter().filter(|seen| **seen == title).count() + 1;

            titles.push(title.clone());

            if count > 1 {
                embed.title = Some(format!("{title} ({count})"));
            }
        }
    }
}

fn units(text: Option<&str>) -> usize {
    text.map_or(0, |text| text.encode_utf16().count())
}

fn message_text(embeds: &[Embed]) -> usize {
    embeds
        .iter()
        .map(|embed| {
            let fields: usize = embed
                .fields
                .iter()
                .map(|field| units(Some(field.name.as_str())) + units(Some(field.value.as_str())))
                .sum();

            units(embed.title.as_deref())
                + units(embed.description.as_deref())
                + units(embed.footer.as_ref().map(|footer| footer.text.as_str()))
                + units(embed.author.as_ref().map(|author| author.name.as_str()))
                + fields
        })
        .sum()
}

// ! Under the accounts' own names, a message gathers one account's notices only.
pub(super) fn fits<K: RequestKind>(shared: &Shared<K>, notices: &[Notice]) -> bool {
    let identity = read_locked(&shared.targets).discord.identity;
    let one_author = notices.first().is_none_or(|first| {
        notices
            .iter()
            .all(|notice| notice.account_id == first.account_id)
    });

    notices.len() <= EMBEDS_MAX
        && (!identity || one_author)
        && message_text(&embeds(shared, notices, &mut None)) <= MESSAGE_TEXT_MAX
}

fn picture_url<K: RequestKind>(
    shared: &Shared<K>,
    url: Option<&str>,
    attachment: &mut Option<AttachmentType>,
) -> Option<String> {
    let url = url?;

    if let Some((name, bytes)) = shared.test_picture(url) {
        *attachment = Some((name, bytes));

        return Some(format!("{ATTACHMENT_SCHEME}{name}"));
    }

    shared.cdn(Some(url)).map(str::to_owned)
}

// ! Leading spaces keep a line's start: Discord still reads ` - item` as a list.
fn marked(text: &str) -> impl Iterator<Item = (char, bool)> + Clone + '_ {
    text.chars().scan(true, |line_start, ch| {
        let special = MARKDOWN.contains(&ch) || (*line_start && MARKDOWN_LINE_START.contains(&ch));

        *line_start = ch == '\n' || (*line_start && ch.is_whitespace());

        Some((ch, special))
    })
}

// ! Escapes and clips in one pass, so a cut never separates an escape from its character.
fn markdown_clip(text: &str, max: usize) -> (String, bool) {
    clip(
        marked(text),
        max,
        |(ch, special)| ch.len_utf16() + usize::from(*special),
        |escaped, (ch, special)| {
            if *special {
                escaped.push('\\');
            }

            escaped.push(*ch);
        },
    )
}

fn markdown(text: &str, max: usize) -> String {
    markdown_clip(text, max).0
}

pub(super) fn embed<K: RequestKind>(
    shared: &Shared<K>,
    notice: &Notice,
    attachment: &mut Option<AttachmentType>,
) -> Embed {
    let mut embed = match &notice.layout {
        Layout::Full => full_embed(shared, notice, attachment),
        Layout::Line { line, image } => Embed {
            description: Some(line_text(shared, notice, line)),
            color: notice.color,
            thumbnail: image
                .then(|| shared.picture(&notice.context))
                .flatten()
                .and_then(|url| picture_url(shared, Some(url), attachment))
                .map(|url| EmbedMedia { url }),
            ..Embed::default()
        },
    };

    embed.footer = footer(shared, notice, attachment);

    embed
}

// ! The account a message is about always signs it, even when the message already goes under
// that account's name. A full message names the app in its author line; a line, without one,
// signs with it.
fn footer<K: RequestKind>(
    shared: &Shared<K>,
    notice: &Notice,
    attachment: &mut Option<AttachmentType>,
) -> Option<EmbedFooter> {
    let signature = (notice.layout != Layout::Full).then(|| heading(shared));
    let account = notice.account_name();
    let text = match (account, signature) {
        (Some(name), Some(signature)) => format!("{name} · {signature}"),
        (Some(name), None) => name.to_owned(),
        (None, Some(signature)) => signature,
        (None, None) => return None,
    };

    Some(EmbedFooter {
        text: clip_text(&text, FOOTER_MAX),
        icon_url: account.and_then(|_| {
            picture_url(shared, notice.context.account_avatar.as_deref(), attachment)
        }),
    })
}

// ! Who a message comes from: the account it is about, under its own name and picture, or the
// app with its logo when it is about no account. Off, every message keeps the webhook's own
// picture under the app's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Author {
    pub name: String,
    pub avatar: Option<String>,
}

pub(crate) fn author<K: RequestKind>(
    shared: &Shared<K>,
    notice: Option<&Notice>,
    identity: bool,
) -> Author {
    let app = || Author {
        name: shared.app.name.to_owned(),
        avatar: identity.then(|| shared.brand.logo_url.to_owned()),
    };

    if !identity {
        return app();
    }

    match notice.and_then(|notice| Some((notice.account_name()?, notice))) {
        Some((name, notice)) if username_allowed(name) => Author {
            name: clip_text(name, USERNAME_MAX),
            avatar: shared
                .cdn(notice.context.account_avatar.as_deref())
                .map(str::to_owned)
                .or_else(|| Some(shared.brand.logo_url.to_owned())),
        },
        _ => app(),
    }
}

// ! Discord refuses a webhook name holding one of its own names or marks, or the two mention words
// alone.
fn username_allowed(name: &str) -> bool {
    let lower = name.trim().to_lowercase();

    !lower.is_empty()
        && !USERNAME_REFUSED.iter().any(|word| lower.contains(word))
        && !USERNAME_REFUSED_ALONE.contains(&lower.as_str())
}

// ! Inline code shows every character as typed: a backtick, which would end it, reads as `ˋ`.
fn code_clip(text: &str, max: usize) -> (String, bool) {
    clip(
        text.chars(),
        max,
        |ch| ch.len_utf16(),
        |code, ch| code.push(if *ch == '`' { 'ˋ' } else { *ch }),
    )
}

// ! A code block shows its text as typed, but for the invisible space that breaks each run of
// backticks long enough to close it: whatever a chatter writes, the block closes only where the
// app closes it.
fn block_clip(text: &str, max: usize) -> (String, bool) {
    let chars: Vec<char> = text.chars().collect();
    let mut marked = Vec::with_capacity(chars.len());

    for run in chars.chunk_by(|a, b| *a == '`' && *b == '`') {
        let broken = run[0] == '`' && run.len() >= FENCE_RUN_MIN;

        marked.extend(run.iter().map(|ch| (*ch, broken)));
    }

    clip(
        marked.into_iter(),
        max,
        |(ch, broken)| ch.len_utf16() + if *broken { FENCE_BREAK.len_utf16() } else { 0 },
        |code, (ch, broken)| {
            code.push(*ch);

            if *broken {
                code.push(FENCE_BREAK);
            }
        },
    )
}

struct DiscordLine<'a, K: RequestKind> {
    shared: &'a Shared<K>,
    context: &'a Context,
}

// ! The user's own words are escaped like a name: a line reads the same on every target, and
// only the user's own markers style it. A link's address never holds a bracket that would end it.
impl<K: RequestKind> LineTarget for DiscordLine<'_, K> {
    fn text(&self, part: &str, code: Option<Style>, room: usize) -> (String, bool) {
        match code {
            Some(Style::CodeBlock) => block_clip(part, room),
            Some(_) => code_clip(part, room),
            None => markdown_clip(part, room),
        }
    }

    fn channel(&self, code: bool, link: bool) -> String {
        let Some(name) = channel_name(self.context) else {
            return String::new();
        };

        if code {
            return code_clip(name, CHANNEL_NAME_MAX).0;
        }

        let name = markdown(name, CHANNEL_NAME_MAX);

        match self.shared.channel_url(self.context).filter(|_| !link) {
            Some(url) => format!("[{name}]({url})"),
            None => name,
        }
    }

    fn mention(&self, mention: &Mention) -> String {
        mention.to_string()
    }

    fn open<'a>(&self, mark: &'a Mark) -> Cow<'a, str> {
        match mark {
            Mark::Style(Style::CodeBlock) => Cow::Borrowed(CODE_BLOCK_OPEN),
            Mark::Style(style) => Cow::Borrowed(style.marker()),
            Mark::Link(_) => Cow::Borrowed("["),
        }
    }

    fn close<'a>(&self, mark: &'a Mark) -> Cow<'a, str> {
        match mark {
            // ! On a line of its own: a block's last backtick never joins its fence.
            Mark::Style(Style::CodeBlock) => Cow::Borrowed(CODE_BLOCK_CLOSE),
            Mark::Style(style) => Cow::Borrowed(style.marker()),
            Mark::Link(url) => Cow::Owned(format!(
                "]({})",
                url.replace('(', "%28").replace(')', "%29")
            )),
        }
    }
}

fn line_text<K: RequestKind>(shared: &Shared<K>, notice: &Notice, line: &Line) -> String {
    let target = DiscordLine {
        shared,
        context: &notice.context,
    };

    clip_line(
        &notice.shown_line(&line.below_its_mentions()),
        DESCRIPTION_MAX,
        &target,
    )
}

fn full_embed<K: RequestKind>(
    shared: &Shared<K>,
    notice: &Notice,
    attachment: &mut Option<AttachmentType>,
) -> Embed {
    let context = &notice.context;
    let language = notice.language;
    let mut embed = Embed {
        author: Some(EmbedAuthor {
            name: clip_text(&heading(shared), AUTHOR_NAME_MAX),
            url: Some(shared.brand.site_url.to_owned()),
            icon_url: Some(shared.brand.logo_url.to_owned()),
        }),
        // ! The title links to the event's own page (a drop's game, a badge, a
        // reward campaign) when it is about one.
        title: Some(markdown(&notice.title, TITLE_MAX)),
        url: notice.page_url.clone(),
        color: notice.color,
        timestamp: Some(notice.at.to_string()),
        ..Embed::default()
    };

    embed.fields.push(EmbedField {
        name: shared.text(language, "notify_kind", &[]),
        value: clip_text(&notice.label, FIELD_VALUE_MAX),
        inline: true,
    });

    if let Some(name) = channel_name(context) {
        let name = markdown(name, CHANNEL_NAME_MAX);
        let value = match shared.channel_url(context) {
            Some(url) => format!("[{name}]({url})"),
            None => name,
        };

        embed.fields.push(EmbedField {
            name: shared.text(language, "notify_streamer", &[]),
            value,
            inline: true,
        });
    }

    if let Some(fact) = &context.fact {
        embed.fields.push(EmbedField {
            name: fact.name.clone(),
            value: clip_text(&fact.value, FIELD_VALUE_MAX),
            inline: true,
        });
    }

    // ! Under the sentence in the title: the test's event in bold, then the detail in the room left.
    let lead = notice
        .lead
        .as_deref()
        .map(|lead| format!("**{}**", markdown(lead, TITLE_MAX)));
    let room = DESCRIPTION_MAX.saturating_sub(
        lead.as_ref()
            .map_or(0, |lead| lead.encode_utf16().count() + 1),
    );
    let detail = notice
        .detail
        .as_deref()
        .map(|detail| markdown(detail, room));
    let room = room.saturating_sub(
        detail
            .as_ref()
            .map_or(0, |detail| detail.encode_utf16().count() + 1),
    );
    let quote = notice
        .quote
        .as_deref()
        .filter(|quote| !quote.is_empty())
        .and_then(|quote| quoted(quote, room));
    let description: Vec<String> = lead.into_iter().chain(detail).chain(quote).collect();

    embed.description = (!description.is_empty()).then(|| description.join("\n"));

    embed.thumbnail = picture_url(shared, context.avatar.as_deref(), attachment)
        .or_else(|| picture_url(shared, context.art.as_deref(), attachment))
        .map(|url| EmbedMedia { url });
    embed.image =
        picture_url(shared, context.reward.as_deref(), attachment).map(|url| EmbedMedia { url });

    embed
}

// ! A code block on its own lines, its text as typed: none left once its fences take the room.
fn quoted(text: &str, room: usize) -> Option<String> {
    let fences = CODE_BLOCK_OPEN.encode_utf16().count() + CODE_BLOCK_CLOSE.encode_utf16().count();
    let (text, _) = block_clip(text, room.checked_sub(fences)?);

    (!text.is_empty()).then(|| format!("{CODE_BLOCK_OPEN}{text}{CODE_BLOCK_CLOSE}"))
}

// ! The embed as the webhook sends it, and as the settings page previews it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "DiscordEmbedType"))]
pub struct Embed {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub description: Option<String>,
    pub color: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub author: Option<EmbedAuthor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub thumbnail: Option<EmbedMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub image: Option<EmbedMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub footer: Option<EmbedFooter>,
    pub fields: Vec<EmbedField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "DiscordEmbedAuthorType")
)]
pub struct EmbedAuthor {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "DiscordEmbedFooterType")
)]
pub struct EmbedFooter {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "DiscordEmbedMediaType")
)]
pub struct EmbedMedia {
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "DiscordEmbedFieldType")
)]
pub struct EmbedField {
    pub name: String,
    pub value: String,
    pub inline: bool,
}
