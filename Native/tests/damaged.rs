//! Damaged files: whatever Dolisty reads from elsewhere (exports of other
//! apps, emails, calendars, pictures, links, backups) is broken at random
//! and read. Nothing may panic, and what was read must survive being saved
//! and exported.
//!
//! The changes come from a fixed seed, so a failure repeats. The message
//! names the sample and the round; `DOLISTY_DAMAGE_ROUNDS` runs more of them
//! and `DOLISTY_DAMAGE_SEED` other ones.

use chrono::{NaiveDate, NaiveDateTime, Utc};
use dolisty::core::capture::Capture;
use dolisty::core::model::AppData;
use dolisty::core::{caldav, filter, ics, import, livecal, lock, outline, parser, recurrence, store};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// A small random number generator (splitmix64): the same everywhere.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// Pieces that have broken readers before: huge and negative numbers, bad
/// dates, characters longer than a byte, unfinished quotes and escapes.
const PIECES: &[&[u8]] = &[
    b"\"", b"\\", b"\r\n", b"\n ", b"\0", b",", b";", b":", b"=", b"=?UTF-8?B?", b"=?utf-8?q?=F",
    b"99999999999999999999", b"-1", b"0", b"4294967296", b"2026-02-30", b"99991231T235959Z",
    b"00000000T000000", b"24:60", b"P99999999999W", b"-PT0S", b"FREQ=DAILY;INTERVAL=0",
    b"FREQ=YEARLY;BYDAY=-54MO;COUNT=4294967295", b"{", b"[[[[[[[[", b"]", b"null", b"%", b"%F0%9F",
    b"\xff\xfe", b"\xf0\x9f\x98\x80", "\u{130}".as_bytes(), "\u{1E9E}".as_bytes(),
    "\u{2028}".as_bytes(), "\u{feff}".as_bytes(), "e\u{301}".as_bytes(), b"BEGIN:VEVENT\r\n",
    b"END:VTODO\r\n", b"--b\r\n", b"every ", b" at ",
];

fn damage(sample: &[u8], dice: &mut Dice) -> Vec<u8> {
    let mut out = sample.to_vec();
    for _ in 0..=dice.below(6) {
        let at = dice.below(out.len() + 1);
        let end = (at + dice.below(24)).min(out.len());
        match dice.below(7) {
            0 if at < out.len() => out[at] ^= 1 << dice.below(8),
            1 if at < out.len() => out[at] = dice.next() as u8,
            2 => out.truncate(at),
            3 => {
                out.drain(at..end);
            }
            4 => {
                let again = out[at..end].to_vec();
                let to = dice.below(out.len() + 1);
                out.splice(to..to, again);
            }
            _ => {
                let piece = PIECES[dice.below(PIECES.len())];
                out.splice(at..(at + dice.below(4)).min(out.len()), piece.iter().copied());
            }
        }
    }
    out
}

fn number(name: &str, or: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(or)
}

/// Read each sample whole, then broken in many ways.
fn try_all(samples: &[(&str, &[u8])], rounds: u64, read: impl Fn(&str, &[u8])) {
    let rounds = number("DOLISTY_DAMAGE_ROUNDS", rounds);
    let seed = number("DOLISTY_DAMAGE_SEED", 1);
    for (n, (name, sample)) in samples.iter().enumerate() {
        read(name, sample);
        for round in 0..rounds {
            let bytes = damage(sample, &mut Dice(seed ^ (n as u64) << 48 ^ round << 8));
            if catch_unwind(AssertUnwindSafe(|| read(name, &bytes))).is_err() {
                panic!(
                    "{name}, round {round}, seed {seed}: reading this failed:\n{}",
                    String::from_utf8_lossy(&bytes).escape_debug()
                );
            }
        }
    }
}

fn now() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, 30)
        .unwrap()
        .and_hms_opt(9, 0, 0)
        .unwrap()
}

/// What was read can be saved, read again and written in every format.
fn survives(data: &mut AppData) {
    store::normalise(data);
    let text = serde_json::to_string(data).unwrap();
    serde_json::from_str::<AppData>(&text).unwrap();
    let mut again = AppData::default();
    let _ = store::import_json(&mut again, &store::export_json(data));
    store::export_csv(data);
    ics::export(data);
    outline::export(data, true);
    // Completing a repeating task works out its next date.
    let ids: Vec<String> = data.tasks.iter().take(8).map(|t| t.id.clone()).collect();
    for id in ids {
        data.toggle(&id, now());
    }
}

const TODOIST: &str = "TYPE,CONTENT,DESCRIPTION,PRIORITY,INDENT,AUTHOR,RESPONSIBLE,DATE,DATE_LANG,TIMEZONE,DURATION,DURATION_UNIT,DEADLINE,DEADLINE_LANG\nsection,Plans,,,,,,,,,,,,\ntask,Book venue @call,\"two\nlines\",1,1,Ann (1),,every monday 10:00,en,Europe/Berlin,30,minute,2026-12-31,en\ntask,Ask \"\"Bob\"\",,4,2,Ann (1),,14 Feb,en,,,,,\nnote,A comment,,,,,,,,,,,,\n";
const TICKTICK: &str = "\"Date: 2026-12-07+0000\"\n\"Version: 7.1\"\n\"Status: \n0 Normal\n1 Completed\n2 Archived\"\n\"Folder Name\",\"List Name\",\"Title\",\"Kind\",\"Tags\",\"Content\",\"Is Check list\",\"Start Date\",\"Due Date\",\"Reminder\",\"Repeat\",\"Priority\",\"Status\",\"Created Time\",\"Completed Time\",\"Order\",\"Timezone\",\"Is All Day\",\"Is Floating\",\"Column Name\",\"Column Order\",\"View Mode\",\"taskId\",\"parentId\"\n\"Home\",\"Chores\",\"Vacuum\",\"TEXT\",\"weekly, house\",\"\",\"N\",\"\",\"2026-12-09T09:00:00+0000\",\"\",\"RRULE:FREQ=WEEKLY;INTERVAL=1\",\"5\",\"0\",\"\",\"\",\"1\",\"UTC\",\"false\",\"false\",\"\",\"\",\"list\",\"10\",\"\"\n\"Home\",\"Chores\",\"Kitchen\",\"TEXT\",\"\",\"\",\"N\",\"\",\"\",\"\",\"\",\"0\",\"2\",\"\",\"2026-12-01T10:00:00+0000\",\"2\",\"UTC\",\"true\",\"false\",\"\",\"\",\"list\",\"11\",\"10\"\n";
const OUTLOOK: &str = "Subject,Due Date,Notes,Importance,Categories,Date Completed,List\n\"Pay, rent\",12/31/2026,\"Bank \"\"A\"\"\",High,\"home;money\",,House\nCall Žofia,31.12.2026 9:30,,Low,,1/2/2026,\n";
const DOLISTY_CSV: &str = "ID,ParentID,Title,Notes,IsChecked,CompletedAt,Priority,DueDate,DueTime,Deadline,Duration,Repeat,Project,Section,Tags,Assignee\n\"a1\",\"\",\"Plan\",\"n\",\"false\",\"\",\"1\",\"2026-12-31\",\"09:00\",\"2027-01-02\",\"45\",\"FREQ=MONTHLY;BYDAY=2TU\",\"Work\",\"Doing\",\"a, b\",\"Ann\"\n\"a2\",\"a1\",\"Sub\",\"\",\"true\",\"2026-12-01T10:00:00+00:00\",\"4\",\"\",\"\",\"\",\"\",\"\",\"Work\",\"\",\"\",\"\"\n";
const LIST: &str = "# Groceries\n- milk tomorrow 5pm\n\t- oat {friday}\n\t\t* [x] tick\n1. bread every 2 weeks @shop\n  - 🥐 croissants p1 #Home for 30m\n";
const CALENDAR: &str = "BEGIN:VCALENDAR\r\nX-WR-CALNAME:Work\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Bratislava\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:e1\r\nDTSTART:20261208T090000\r\nDTEND:20261208T103000\r\nSUMMARY:Stand-up\\, team\r\nLOCATION:Room 2\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:e3\r\nDTSTART;TZID=Europe/Bratislava:20261207T180000\r\nDURATION:PT1H\r\nRRULE:FREQ=WEEKLY;COUNT=3;BYDAY=MO,WE\r\nEXDATE:20261214T180000\r\nSUMMARY:Choir with a long nam\r\n e folded\r\nEND:VEVENT\r\nBEGIN:VTODO\r\nUID:t1\r\nSUMMARY:Pay invoice\r\nDUE;VALUE=DATE:20261210\r\nPRIORITY:1\r\nCATEGORIES:money,work\r\nDESCRIPTION:Line one\\nline two\r\nRRULE:FREQ=MONTHLY;BYMONTHDAY=31\r\nBEGIN:VALARM\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
const EMAIL: &str = "From: =?UTF-8?Q?Jana_Nov=C3=A1kov=C3=A1?= <jana@example.com>\r\nSubject: =?UTF-8?B?RndkOiBQbMOhbg==?=\r\n =?ISO-8859-2?Q?_tomorrow_=B9?=\r\nDate: Wed, 30 Dec 2026 10:00:00 +0100\r\nContent-Type: multipart/alternative; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nHello =E2=82=AC soft=\r\nbreak\r\n--b\r\nContent-Type: text/html; charset=windows-1250\r\nContent-Transfer-Encoding: base64\r\n\r\nPHA+SGk8YnI+dGhlcmUgJmFtcDsgJiM4MzY0OzwvcD4=\r\n--b--\r\n";
const HTML_EMAIL: &str = "Subject: Fwd: Re: Order\nFrom: shop@example.com\nContent-Type: text/html\n\n<html><style>p{}</style><body><p>One &lt;two&gt; &#x20AC; &nbsp;</p><ul><li>a<li>b</ul><script>x</script></body>";
const BACKUP: &str = r##"{"version":1,"timestamp":"2026-03-12T10:00:00.000Z","tasks":[{"id":"t1","title":"From web","isChecked":false,"priority":2,"isRecurring":true,"recurrenceRule":{"type":"weekly","interval":1},"dueDate":"2026-12-31","dueTime":"09:00","kanbanOrder":1,"createdDate":"2026-03-01T08:00:00.000Z","projectId":"p1","sectionId":"s1","attachments":[],"updatedAt":"2026-03-02T08:00:00.000Z"},{"id":"t2","title":"Child","parentId":"t1","projectId":"gone"}],"projects":[{"id":"p1","name":"School","color":"#808080","parentId":"g1"}],"projectGroups":[{"id":"g1","name":"Personal","sortOrder":1}],"sections":[{"id":"s1","name":"Doing","projectId":"p1"}]}"##;

#[test]
fn exports_of_other_apps() {
    let samples: &[(&str, &[u8])] = &[
        ("todoist.csv", TODOIST.as_bytes()),
        ("ticktick.csv", TICKTICK.as_bytes()),
        ("outlook.csv", OUTLOOK.as_bytes()),
        ("dolisty.csv", DOLISTY_CSV.as_bytes()),
        ("list.md", LIST.as_bytes()),
        ("todos.ics", CALENDAR.as_bytes()),
    ];
    try_all(samples, 700, |name, bytes| {
        let text = String::from_utf8_lossy(bytes);
        let mut data = AppData::default();
        if let Ok(batch) = import::read(name, &text, now()) {
            import::apply(&mut data, batch);
        }
        survives(&mut data);
    });
}

#[test]
fn backups_and_locked_files() {
    try_all(&[("backup.json", BACKUP.as_bytes())], 1500, |_, bytes| {
        let mut data = AppData::default();
        if store::import_json(&mut data, &String::from_utf8_lossy(bytes)).is_ok() {
            survives(&mut data);
        }
    });
    let key = lock::LockKey::with_rounds("2468", 1);
    let sealed = key.seal(BACKUP.as_bytes());
    let text = lock::to_text(&sealed);
    try_all(&[("data.json, locked", &sealed)], 1500, |_, bytes| {
        // Not `for_file`: a damaged number of rounds may take minutes.
        let opened = key.open(bytes);
        assert!(opened.is_err() || opened.unwrap() == BACKUP.as_bytes());
    });
    try_all(&[("locked in the browser", text.as_bytes())], 1500, |_, bytes| {
        lock::from_text(&String::from_utf8_lossy(bytes));
    });
}

#[test]
fn backups_of_auto_export() {
    use dolisty::backup;
    let dir = tempfile::tempdir().unwrap();
    let mut data = AppData::default();
    store::import_json(&mut data, BACKUP).unwrap();
    let from = store::Store::new(dir.path().join("from"));
    from.attach_bytes("note.txt", b"hello").unwrap();
    let made = backup::write(backup::Job {
        folder: dir.path().join("backups"),
        device: "pc".into(),
        password: None,
        keep: 5,
        day: now().date(),
        data,
        attachments: from.attachments_dir(),
        last: None,
    });
    let bytes = std::fs::read(made.unwrap().unwrap().path).unwrap();
    let to = store::Store::new(dir.path().join("to"));
    try_all(&[("backup.zip", &bytes)], 1500, |_, bytes| {
        let file = std::io::Cursor::new(bytes.to_vec());
        if let Ok(mut opened) = backup::open_from(file, None) {
            survives(&mut opened.data);
            let _ = opened.put_files(&to);
        }
    });
    // Nothing landed beside the folder it belongs in.
    let left = std::fs::read_dir(&to.dir).unwrap().flatten();
    assert!(left.into_iter().all(|e| e.file_name() == "attachments"));
}

#[test]
fn emails_and_links() {
    let samples: &[(&str, &[u8])] = &[
        ("mail.eml", EMAIL.as_bytes()),
        ("html.eml", HTML_EMAIL.as_bytes()),
    ];
    try_all(samples, 2500, |_, bytes| {
        Capture::from_email(bytes);
        if let Some(capture) = Capture::from_mailbox(bytes, true) {
            let mut data = AppData::default();
            capture.add(&mut data, &Default::default(), now());
            survives(&mut data);
        }
    });
    let link = "dolisty:add?title=Caf%C3%A9+menu&url=https%3A%2F%2Fexample.com&text=a%20b&notes=n";
    try_all(&[("link", link.as_bytes())], 2500, |_, bytes| {
        Capture::from_link(&String::from_utf8_lossy(bytes));
    });
}

#[test]
fn calendars() {
    try_all(&[("work.ics", CALENDAR.as_bytes())], 3000, |_, bytes| {
        let text = String::from_utf8_lossy(bytes);
        let day = now().date();
        let mut data = AppData::default();
        let batch = import::ics_todos(&text, None);
        import::apply(&mut data, batch);
        ics::parse(&text, "work");
        for task in &data.tasks {
            let days = chrono::Duration::days(40);
            recurrence::occurrences(task, day - days, day + days);
        }
        survives(&mut data);
        caldav::parse(&text);
        let items = livecal::read("/tmp/work.ics", &text);
        for item in items.items.values() {
            caldav::parse(item);
        }
        livecal::write(&items, "work");
        livecal::round(&Default::default(), Some(&text), "work", Utc::now());
    });
}

#[test]
fn typed_text() {
    let samples: &[(&str, &[u8])] = &[
        ("quick add", "Call Anna next friday 5:30pm every 2 weeks #Work @phone +Bob p1 {31 Dec} for 1h30m".as_bytes()),
        ("quick add in Slovak", "Zavolať mame zajtra o 17:30 každý druhý pondelok #Práca p2".as_bytes()),
        ("quick add in Japanese", "明日の午後5時に電話 毎週月曜日".as_bytes()),
    ];
    try_all(samples, 1200, |_, bytes| {
        let text = String::from_utf8_lossy(bytes);
        for code in ["en", "sk", "ja", "tr"] {
            parser::parse_lang(&text, now(), &["Work".into(), "Práca".into()], code);
        }
        parser::parse_duration(&text);
    });
    let query = "(p1 | today) & @work & !#Home & search: \"a b\" & 7 days";
    try_all(&[("filter", query.as_bytes())], 2500, |_, bytes| {
        let _ = filter::parse(&String::from_utf8_lossy(bytes), now().date());
    });
}

/// Found by the tests above with more rounds: numbers past the calendar's
/// end closed the program, also when typed into quick add.
#[test]
fn numbers_past_the_end_of_time() {
    for text in [
        "Call in 4000000000 days",
        "Call in 4000000000 weeks",
        "Call in 4000000000 years",
        "Volať o 4000000000 týždňov",
        "Call every 4000000000 hours",
        "Call every 4000000000 years",
        "Call for 99999999999999h 30m",
    ] {
        for code in ["en", "sk"] {
            let parsed = parser::parse_lang(text, now(), &[], code);
            let mut data = AppData::default();
            data.add_parsed(parsed, &Default::default());
            survives(&mut data);
        }
    }
    let event = |more: &str| {
        format!("BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:e\nDTSTART:20261230T090000\n{more}\nEND:VEVENT\nEND:VCALENDAR\n")
    };
    for more in [
        "DURATION:P9223372036854775807W",
        "DURATION:P99999999999D\nRRULE:FREQ=DAILY",
        "RRULE:FREQ=WEEKLY;INTERVAL=4294967295",
        "RRULE:FREQ=YEARLY;INTERVAL=4294967295",
    ] {
        let read = ics::parse(&event(more), "e");
        assert!(!read.events.is_empty(), "{more}");
        caldav::parse(&event(more)).unwrap();
    }
}

#[test]
fn pictures_and_text_previews() {
    use dolisty::ui::preview;
    use image::ImageFormat::*;
    let picture = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(23, 17, |x, y| {
        image::Rgb([(x * 11) as u8, (y * 15) as u8, (x * y) as u8])
    }));
    let made: Vec<(String, Vec<u8>)> = [Png, Jpeg, Gif, Bmp, WebP, Ico]
        .into_iter()
        .map(|format| {
            let mut out = std::io::Cursor::new(Vec::new());
            // Icons hold colours with transparency only.
            if format == Ico {
                let clear = image::DynamicImage::ImageRgba8(picture.to_rgba8());
                clear.write_to(&mut out, format).unwrap();
            } else {
                picture.write_to(&mut out, format).unwrap();
            }
            (format!("{format:?}"), out.into_inner())
        })
        .collect();
    let samples: Vec<(&str, &[u8])> = made.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
    for (name, bytes) in &samples {
        let read = preview::decode_image(bytes);
        assert_eq!(read.expect(name).resolution(), [23, 17]);
    }
    try_all(&samples, 400, |_, bytes| {
        preview::decode_image(bytes);
        preview::load_text(bytes);
    });
}
