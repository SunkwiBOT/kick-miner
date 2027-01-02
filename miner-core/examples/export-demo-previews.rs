// ! Writes the demo's notification previews (`ui/src/lib/demo/previews/<language>.json`, read by
// `demo-previews.ts`): the demo has no notification code of its own, so each language's previews
// are rendered here by the miner's own, for every format the settings page can ask for, from the
// samples the demo's settings page sends (one per demo account, in their order, so the preview
// turns through them as it does through the user's own accounts) and each account's latest event
// of a kind in the demo Journal, as the miner tells them. The files hold no moment nor version of
// their own: the demo puts its own in (`VERSION_MARKER`, an empty `timestamp`). The day's summary
// is there too, of a made-up day about the demo's own names, its picture whole.
// Usage, from the app's root: `npm run demo:previews` (`node_modules/miner-kit/ui/demo-previews.mjs`
// writes the data file it reads).
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use miner_core::api::{InstallKind, NotificationPreviewEntry, NotificationPreviewRequest};
use miner_core::config::GlobalSettings;
use miner_core::events::MinerEvent;
use miner_core::i18n;
use miner_core::notifications::{preview_kinds, Notifier, Recent};
use miner_core::requests::RequestKind;
use miner_core::summary;
use miner_kit::notifications::format::{NotificationFormat, NotificationMode};
use miner_kit::notifications::NotificationSample;
use miner_kit::summary::{Day, SummaryFormat, SummaryStyle};
use serde::Deserialize;

const MODES: [NotificationMode; 3] = [
    NotificationMode::Normal,
    NotificationMode::Compact,
    NotificationMode::Custom,
];

// ! `demo-previews.ts` reads each variant under the same key.
fn variant_key(mode: NotificationMode, show_image: bool, identity: bool) -> String {
    let mode = serde_json::to_value(mode).expect("mode serialized");

    format!(
        "{}|{show_image}|{identity}",
        mode.as_str().expect("mode as text")
    )
}

const SUMMARIES: [(SummaryFormat, SummaryStyle); 3] = [
    (SummaryFormat::Picture, SummaryStyle::App),
    (SummaryFormat::Picture, SummaryStyle::Strip),
    (SummaryFormat::Text, SummaryStyle::App),
];

// ! The same: a text has no style.
fn summary_key(format: SummaryFormat, style: SummaryStyle, virtual_bets: bool) -> String {
    let text = |value: serde_json::Value| value.as_str().expect("a name").to_owned();
    let format_name = text(serde_json::to_value(format).expect("format serialized"));

    let look = match format {
        SummaryFormat::Picture => format!(
            "SUMMARY|{format_name}|{}",
            text(serde_json::to_value(style).expect("style serialized"))
        ),
        SummaryFormat::Text => format!("SUMMARY|{format_name}"),
    };

    if virtual_bets {
        format!("{look}|VIRTUAL")
    } else {
        look
    }
}

// ! One day whatever the date of the export: a picture holds its own.
fn demo_day(language: &str, samples: &[NotificationSample], virtual_bets: bool) -> Day {
    let mut day = summary::sample(
        language,
        jiff::civil::date(2026, 12, 9),
        false,
        virtual_bets,
        Vec::new(),
    );

    for (attention, sample) in day.attention.iter_mut().zip(samples) {
        let name = if attention.of.channel {
            &sample.channel_name
        } else {
            &sample.account_name
        };

        attention.of.name = name.clone().expect("a demo sample is named");
    }

    day
}

#[derive(Deserialize)]
struct DemoPreviewData {
    samples: Vec<NotificationSample>,
    events: Vec<MinerEvent>,
}

// ! The demo draws its accounts' pictures itself and gives each preview its own.
fn demo_data(path: &Path) -> (Vec<NotificationSample>, Recent) {
    let text = std::fs::read_to_string(path).expect("readable demo preview data");
    let data: DemoPreviewData = serde_json::from_str(&text).expect("demo preview data as JSON");
    let kinds = preview_kinds();
    let mut recent = Recent::new();

    for event in data.events {
        if !kinds.contains(&event.kind) {
            continue;
        }

        let latest = recent.entry(event.account_id.clone()).or_default();

        if latest
            .get(&event.kind)
            .is_none_or(|known| known.at < event.at)
        {
            latest.insert(event.kind, event);
        }
    }

    let samples = data
        .samples
        .into_iter()
        .map(|sample| NotificationSample {
            account_avatar: None,
            ..sample
        })
        .collect();

    (samples, recent)
}

// ! `demo-previews.ts` puts the demo's version in its place.
const VERSION_MARKER: &str = "{version}";

fn without_moment(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(fields) => {
            for (key, field) in fields.iter_mut() {
                if key == "timestamp" {
                    *field = serde_json::Value::String(String::new());
                } else {
                    without_moment(field);
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(without_moment),
        _ => {}
    }
}

// ! `demo-previews.ts` puts a moment of the demo's own in its place.
const DEADLINE_MARKER: &str = "{deadline}";

// ! A Drop's claim deadline is counted from now: written as it is, every export would differ.
fn without_deadline(entries: &mut [NotificationPreviewEntry], name: &str) {
    for preview in entries.iter_mut().flat_map(|entry| &mut entry.previews) {
        let Some(field) = preview
            .discord
            .fields
            .iter_mut()
            .find(|field| field.name == name)
        else {
            continue;
        };

        preview.telegram.text = preview.telegram.text.replace(&field.value, DEADLINE_MARKER);
        preview.ntfy.text = preview.ntfy.text.replace(&field.value, DEADLINE_MARKER);
        field.value = DEADLINE_MARKER.to_owned();
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let usage =
        "usage: export-demo-previews <messages directory> <demo preview data file> <output directory>";
    let messages = PathBuf::from(args.next().expect(usage));
    let (samples, recent) = demo_data(Path::new(&args.next().expect(usage)));
    let out = PathBuf::from(args.next().expect(usage));
    let notifier = Notifier::new(
        &GlobalSettings {
            language: i18n::FALLBACK.to_owned(),
            ..GlobalSettings::default()
        },
        miner_core::requests::log(None),
        InstallKind::Server,
    )
    .expect("notifier built");

    let runtime = tokio::runtime::Runtime::new().expect("runtime");

    std::fs::create_dir_all(&out).expect("output directory");

    for entry in std::fs::read_dir(&out).expect("readable output directory") {
        let path = entry.expect("directory entry").path();

        if path.extension().is_some_and(|e| e == "json") {
            std::fs::remove_file(path).expect("stale previews removed");
        }
    }

    let mut languages: Vec<String> = std::fs::read_dir(&messages)
        .expect("readable messages directory")
        .filter_map(|entry| {
            let path = entry.expect("directory entry").path();

            (path.extension().is_some_and(|e| e == "json"))
                .then(|| path.file_stem()?.to_str().map(str::to_owned))
                .flatten()
        })
        .filter(|tag| i18n::is_known(tag))
        .collect();

    languages.sort();

    for language in languages {
        let resolved = i18n::resolve(&language);
        let mut variants: BTreeMap<String, Vec<NotificationPreviewEntry>> = BTreeMap::new();

        for mode in MODES {
            // ! The normal message always shows its picture: one variant is enough.
            let images: &[bool] = if mode == NotificationMode::Normal {
                &[false]
            } else {
                &[false, true]
            };

            for &show_image in images {
                for identity in [false, true] {
                    let request = NotificationPreviewRequest {
                        format: NotificationFormat {
                            mode,
                            show_image,
                            ..NotificationFormat::default()
                        },
                        language: language.clone(),
                        identity,
                        samples: samples.clone(),
                    };

                    let mut entries = notifier.preview(&request, resolved, &recent);

                    without_deadline(
                        &mut entries,
                        &i18n::text(resolved, "notify_campaign_ends", &[]),
                    );
                    variants.insert(variant_key(mode, show_image, identity), entries);
                }
            }
        }

        for ((format, style), virtual_bets) in SUMMARIES
            .into_iter()
            .flat_map(|look| [(look, false), (look, true)])
        {
            let notice = runtime.block_on(miner_kit::summary::notice::<RequestKind>(
                &summary::LOOK,
                None,
                demo_day(resolved, &samples, virtual_bets),
                format,
                style,
                resolved,
            ));

            variants.insert(
                summary_key(format, style, virtual_bets),
                vec![NotificationPreviewEntry {
                    event: "daily_summary".to_owned(),
                    variables: Vec::new(),
                    default_template: String::new(),
                    previews: vec![notifier.preview_day(&notice)],
                    problem: None,
                }],
            );
        }

        let mut value = serde_json::to_value(&variants).expect("previews serialized");

        without_moment(&mut value);

        std::fs::write(
            out.join(format!("{language}.json")),
            value
                .to_string()
                .replace(miner_core::VERSION, VERSION_MARKER),
        )
        .expect("previews written");
    }
}
