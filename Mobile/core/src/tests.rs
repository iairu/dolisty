use super::*;

fn open() -> (tempfile::TempDir, Arc<Dolisty>) {
    let dir = tempfile::tempdir().unwrap();
    let app = Dolisty::open(
        dir.path().to_string_lossy().into(),
        "Test phone".into(),
        false,
    );
    (dir, app)
}

#[test]
fn quick_add_lands_in_the_right_list_and_is_saved() {
    let (dir, app) = open();
    let id = app
        .add(
            "Buy milk tomorrow 9am p1 #Errands @shop".into(),
            "inbox".into(),
            None,
        )
        .unwrap();
    let t = app.task(id.clone()).unwrap();
    assert_eq!(t.title, "Buy milk");
    assert_eq!(t.priority, 1);
    assert_eq!(t.due_time.as_deref(), Some("09:00"));
    assert_eq!(t.project_name, "Errands");
    assert_eq!(t.tags, vec!["shop".to_string()]);
    assert!(app
        .lists()
        .iter()
        .any(|l| l.kind == "project" && l.name == "Errands" && l.count == 1));
    // Reopened from disk, it is still there.
    let again = Dolisty::open(dir.path().to_string_lossy().into(), "x".into(), false);
    assert!(again.task(id).is_some());
    assert_eq!(again.sync_info().device_name, "Test phone");
}

#[test]
fn a_file_that_cannot_be_read_is_waited_for() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("data.json");
    std::fs::create_dir(&file).unwrap();
    let app = Dolisty::open(dir.path().to_string_lossy().into(), "Phone".into(), false);
    assert!(app.take_note().is_some());
    app.add("Added meanwhile".into(), "inbox".into(), None).unwrap();
    app.clear_all();
    assert!(file.is_dir());
    std::fs::remove_dir(&file).unwrap();
    let mut saved = AppData::default();
    saved.tasks.push(Task::new("Saved before"));
    Store::new(dir.path().to_path_buf()).save(&saved).unwrap();
    assert!(app.tick());
    let (back, _) = Store::new(dir.path().to_path_buf()).load();
    let titles: Vec<&str> = back.tasks.iter().map(|t| t.title.as_str()).collect();
    assert_eq!(titles, ["Saved before", "Added meanwhile"]);
}

#[test]
fn today_and_someday_lists_take_their_context() {
    let (_d, app) = open();
    app.add("Water plants".into(), "today".into(), None)
        .unwrap();
    app.add("Learn piano".into(), "someday".into(), None)
        .unwrap();
    let today = app.tasks("today".into(), false);
    assert_eq!(today.iter().map(|g| g.tasks.len()).sum::<usize>(), 1);
    assert_eq!(today[0].title, "Today");
    let someday = app.tasks("someday".into(), false);
    assert_eq!(someday[0].tasks[0].title, "Learn piano");
    assert!(app
        .tasks("inbox".into(), false)
        .iter()
        .all(|g| g.tasks.iter().all(|t| t.title != "Learn piano")));
}

#[test]
fn subtasks_follow_their_parent_and_toggling_moves_to_the_logbook() {
    let (_d, app) = open();
    let parent = app.add("Trip".into(), "inbox".into(), None).unwrap();
    app.add("Pack".into(), "inbox".into(), Some(parent.clone()))
        .unwrap();
    let rows: Vec<_> = app
        .tasks("inbox".into(), false)
        .into_iter()
        .flat_map(|g| g.tasks)
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].depth, rows[1].depth), (0, 1));
    assert_eq!(rows[0].subtasks_total, 1);
    assert!(app.toggle(parent.clone()).completed);
    assert_eq!(app.tasks("logbook".into(), false)[0].tasks[0].id, parent);
    assert_eq!(app.karma().today, 1);
}

#[test]
fn repeating_tasks_come_back() {
    let (_d, app) = open();
    let id = app
        .add("Stretch every day".into(), "inbox".into(), None)
        .unwrap();
    let got = app.toggle(id);
    assert_eq!(got.next_due.as_deref(), Some("Tomorrow"));
}

#[test]
fn skipping_and_fixed_schedules() {
    let (_d, app) = open();
    let id = app
        .add("Stretch every day".into(), "inbox".into(), None)
        .unwrap();
    assert_eq!(app.skip_occurrence(id.clone()).as_deref(), Some("Tomorrow"));
    let task = app.task(id.clone()).unwrap();
    assert!(!task.checked && !task.repeat_from_due);
    assert!(app.set_repeat_from_due(id.clone(), true));
    assert!(app.task(id.clone()).unwrap().repeat_from_due);
    assert!(app.set_repeat(id.clone(), Some("every last workday".into())));
    assert_eq!(
        app.task(id.clone()).unwrap().repeat.as_deref(),
        Some("Monthly: last workday")
    );
    let plain = app.add("Plain".into(), "inbox".into(), None).unwrap();
    assert_eq!(app.skip_occurrence(plain), None);
}

#[test]
fn alarms_cover_due_times_and_reminders() {
    let (_d, app) = open();
    let id = app
        .add("Dentist tomorrow 10am".into(), "inbox".into(), None)
        .unwrap();
    assert!(app.add_reminder(id.clone(), "1h".into()));
    let alarms = app.alarms(72, 60);
    let mine: Vec<_> = alarms.iter().filter(|a| a.task_id == id).collect();
    assert_eq!(mine.len(), 2);
    assert_eq!(mine[1].at_epoch - mine[0].at_epoch, 3600);
    // Worded for the day it shows, which is the dentist's day.
    assert!(mine[0].body.starts_with("Today"), "{}", mine[0].body);
    let early = app
        .add(
            format!(
                "Flight {} 7am",
                (chrono::Local::now().date_naive() + chrono::Duration::days(2)).format("%Y-%m-%d")
            ),
            "inbox".into(),
            None,
        )
        .unwrap();
    assert!(app.add_reminder(early.clone(), "1d".into()));
    let flight: Vec<_> = app
        .alarms(72, 60)
        .into_iter()
        .filter(|a| a.task_id == early)
        .collect();
    assert!(flight[0].body.starts_with("Tomorrow"), "{}", flight[0].body);
    assert!(app.remove_reminder(id.clone(), 60));
    assert_eq!(
        app.alarms(72, 60)
            .iter()
            .filter(|a| a.task_id == id)
            .count(),
        1
    );
    // Off in preferences: nothing.
    let mut prefs = app.preferences();
    prefs.notifications = false;
    app.set_preferences(prefs);
    assert!(app.alarms(72, 60).is_empty());
}

#[test]
fn location_reminders_become_geofences() {
    let (_d, app) = open();
    let id = app.add("Buy bread".into(), "inbox".into(), None).unwrap();
    assert!(!app.has_location_reminders(None));
    app.set_location(
        id.clone(),
        Some(Place {
            name: "Bakery".into(),
            latitude: 48.1,
            longitude: 17.1,
            radius: 10.0,
            on_leave: false,
        }),
    );
    assert!(app.has_location_reminders(None));
    assert!(!app.has_location_reminders(Some(id.clone())));
    let fences = app.geofences();
    assert_eq!(fences.len(), 1);
    assert_eq!(fences[0].body, "Arriving at Bakery");
    assert_eq!(
        fences[0].place.radius, 50.0,
        "clamped to a radius the systems can watch"
    );
    assert!(app.tasks("inbox".into(), false)[0].tasks[0].has_location);
    assert_eq!(app.recent_places().len(), 1);
    app.toggle(id);
    assert!(app.geofences().is_empty());
}

#[test]
fn editing_a_task() {
    let (_d, app) = open();
    let id = app.add("Draft".into(), "inbox".into(), None).unwrap();
    assert!(app.set_due_text(id.clone(), "next friday 3pm".into()));
    assert_eq!(
        app.task(id.clone()).unwrap().due_time.as_deref(),
        Some("15:00")
    );
    assert!(app.set_repeat(id.clone(), Some("every week".into())));
    assert_eq!(
        app.task(id.clone()).unwrap().repeat.as_deref(),
        Some("Weekly at 3 PM")
    );
    assert!(!app.set_repeat(id.clone(), None));
    app.set_due(id.clone(), None, None);
    assert!(app.task(id.clone()).unwrap().due_date.is_none());
    let p = app.add_project("Work".into()).unwrap();
    app.set_project(id.clone(), Some(p.clone()));
    assert_eq!(app.task(id.clone()).unwrap().project_id, Some(p));
    app.set_tags(id.clone(), vec!["@a".into(), "a".into(), " b ".into()]);
    assert_eq!(app.task(id.clone()).unwrap().tags, vec!["a", "b"]);
    assert_eq!(app.delete(id.clone()), 1);
    assert!(app.task(id).is_none());
}

#[test]
fn preview_shows_what_quick_add_reads() {
    let (_d, app) = open();
    let chips = app.preview("Call Anna tomorrow 9am p2 #Work".into());
    assert!(
        chips.contains(&"Tomorrow 9 AM".to_string())
            || chips.iter().any(|c| c.starts_with("Tomorrow")),
        "{chips:?}"
    );
    assert!(chips.contains(&"P2".to_string()));
    assert!(chips.contains(&"#Work".to_string()));
}

#[test]
fn spoken_text_becomes_quick_add_text() {
    assert_eq!(
        normalise_spoken("call Anna tomorrow at 9 a.m. priority one.".into()),
        "Call Anna tomorrow at 9am p1"
    );
    assert_eq!(
        normalise_spoken("Gym at 6 PM hashtag health".into()),
        "Gym at 6pm #health"
    );
    assert_eq!(
        normalise_spoken("pay rent at 5 o'clock tag home".into()),
        "Pay rent at 5:00 @home"
    );
}

#[test]
fn a_phone_syncs_with_a_computer_by_address() {
    use dolisty::core::model::Task as CoreTask;
    let (_d, app) = open();
    app.add("From the phone".into(), "inbox".into(), None)
        .unwrap();
    // The "computer": the desktop's own sync, listening on a test port.
    let mut desk = AppData::default();
    desk.tasks.push(CoreTask::new("From the desktop"));
    let desk_sync = net::Sync::start(
        net::Config {
            code: "correct horse battery".into(),
            device_id: "zzz".into(),
            device_name: "Desk".into(),
            peers: vec![],
            port: 47381,
            discovery: false,
        },
        &desk,
        || {},
    );
    std::thread::sleep(std::time::Duration::from_millis(200));
    app.set_active(true);
    app.set_sync(
        true,
        "correct horse battery".into(),
        "".into(),
        vec!["127.0.0.1:47381".into()],
    );
    let mut ok = false;
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(150));
        app.tick();
        if app
            .tasks("inbox".into(), false)
            .iter()
            .flat_map(|g| &g.tasks)
            .any(|t| t.title == "From the desktop")
        {
            ok = true;
            break;
        }
    }
    assert!(ok, "{:?}", app.sync_info());
    assert!(app
        .sync_info()
        .devices
        .iter()
        .any(|d| d.last_sync.is_some()));
    drop(desk_sync);
}

#[test]
fn cloud_passphrase_must_be_long_enough() {
    let (_d, app) = open();
    assert!(app
        .webdav_connect(
            "http://127.0.0.1:9/x".into(),
            "".into(),
            "".into(),
            "short".into()
        )
        .is_some());
    assert!(!app.cloud_info().enabled);
    assert!(app
        .dropbox_sign_in_url()
        .starts_with("https://www.dropbox.com/oauth2/authorize?"));
}

#[test]
fn own_dropbox_app_key() {
    let (_d, app) = open();
    assert_eq!(app.cloud_info().dropbox_app_key, "");
    assert!(app.set_dropbox_app_key("not a key".into()).is_some());
    assert!(app
        .set_dropbox_app_key(" abc123def456ghi ".into())
        .is_none());
    assert_eq!(app.cloud_info().dropbox_app_key, "abc123def456ghi");
    assert!(app
        .dropbox_sign_in_url()
        .contains("client_id=abc123def456ghi&"));
    // Signing out keeps the app picked for the next sign-in.
    app.cloud_sign_out();
    assert_eq!(app.cloud_info().dropbox_app_key, "abc123def456ghi");
    assert_eq!(app.own_dropbox_app_steps().len(), 4);
    assert!(app.set_dropbox_app_key("".into()).is_none());
    assert!(!app.dropbox_sign_in_url().contains("abc123def456ghi"));
}

/// A WebDAV folder that keeps its files in memory, with ETags, If-Match and If-None-Match, enough
/// for two phones to sync through it.
fn fake_webdav() -> String {
    fake_webdav_kept().0
}

type Kept = Arc<std::sync::Mutex<std::collections::HashMap<String, (Vec<u8>, u32)>>>;

/// The same, with the files it holds by path.
fn fake_webdav_kept() -> (String, Kept) {
    use std::io::{BufRead, BufReader, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let kept = Kept::default();
    let shared = kept.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() {
                continue;
            }
            let method = line.split(' ').next().unwrap_or("").to_string();
            let path = line.split(' ').nth(1).unwrap_or("").to_string();
            let mut len = 0usize;
            let mut if_match = None;
            let mut if_absent = false;
            loop {
                let mut h = String::new();
                if reader.read_line(&mut h).unwrap_or(0) == 0 || h.trim().is_empty() {
                    break;
                }
                let (k, v) = h.split_once(':').unwrap_or((&h, ""));
                match k.trim().to_ascii_lowercase().as_str() {
                    "content-length" => len = v.trim().parse().unwrap_or(0),
                    "if-none-match" => if_absent = true,
                    "if-match" => if_match = Some(v.trim().to_string()),
                    _ => {}
                }
            }
            let mut body = vec![0; len];
            let _ = reader.read_exact(&mut body);
            let mut kept = shared.lock().unwrap();
            let etag = |n: u32| format!("\"v{n}\"");
            let (status, etag_out, payload) = match (method.as_str(), kept.get(&path)) {
                ("GET" | "HEAD", None) => ("404 Not Found", None, Vec::new()),
                ("GET", Some((bytes, n))) => ("200 OK", Some(etag(*n)), bytes.clone()),
                ("HEAD", Some((_, n))) => ("200 OK", Some(etag(*n)), Vec::new()),
                ("PUT", current) => {
                    let ok = match (&if_match, current) {
                        (Some(m), Some((_, n))) => *m == etag(*n),
                        (Some(_), None) => false,
                        (None, there) => !(if_absent && there.is_some()),
                    };
                    if ok {
                        let n = current.map(|(_, n)| n + 1).unwrap_or(1);
                        kept.insert(path, (body, n));
                        ("201 Created", Some(etag(n)), Vec::new())
                    } else {
                        ("412 Precondition Failed", None, Vec::new())
                    }
                }
                ("DELETE", _) => {
                    kept.remove(&path);
                    ("204 No Content", None, Vec::new())
                }
                _ => ("405 Method Not Allowed", None, Vec::new()),
            };
            let mut head = format!("HTTP/1.1 {status}\r\nConnection: close\r\n");
            if let Some(e) = etag_out {
                head.push_str(&format!("ETag: {e}\r\n"));
            }
            let length = if method == "HEAD" { 0 } else { payload.len() };
            head.push_str(&format!("Content-Length: {length}\r\n\r\n"));
            let _ = stream.write_all(head.as_bytes());
            if method != "HEAD" {
                let _ = stream.write_all(&payload);
            }
        }
    });
    (format!("http://{addr}/Dolisty"), kept)
}

#[test]
fn two_phones_sync_through_a_webdav_folder() {
    let url = fake_webdav();
    let (_a, phone) = open();
    let (_b, tablet) = open();
    let pass = "correct horse battery".to_string();
    assert_eq!(
        phone.webdav_connect(url.clone(), "me".into(), "pw".into(), pass.clone()),
        None
    );
    assert_eq!(
        tablet.webdav_connect(url, "me".into(), "pw".into(), pass),
        None
    );
    assert!(phone.cloud_info().enabled);
    let id = phone
        .add("Synced through the cloud".into(), "inbox".into(), None)
        .unwrap();
    phone.set_active(true);
    tablet.set_active(true);
    let mut arrived = false;
    for _ in 0..120 {
        phone.cloud_sync_now();
        std::thread::sleep(std::time::Duration::from_millis(250));
        tablet.cloud_sync_now();
        std::thread::sleep(std::time::Duration::from_millis(250));
        tablet.tick();
        if tablet.task(id.clone()).is_some() {
            arrived = true;
            break;
        }
    }
    assert!(
        arrived,
        "{:?} / {:?}",
        phone.cloud_info(),
        tablet.cloud_info()
    );
    assert!(tablet.cloud_info().last_sync.is_some());
    tablet.cloud_sign_out();
    assert!(!tablet.cloud_info().enabled);
    assert_eq!(tablet.cloud_info().provider, "webdav");
}

#[test]
fn attached_files_reach_the_other_phone_through_the_cloud() {
    let (url, kept) = fake_webdav_kept();
    let ((_a, phone), (_b, tablet)) = (open(), open());
    let pass = "correct horse battery".to_string();
    for p in [&phone, &tablet] {
        assert_eq!(
            p.webdav_connect(url.clone(), "me".into(), "pw".into(), pass.clone()),
            None
        );
        p.set_active(true);
        p.tick();
    }
    let id = phone.add("Watch it".into(), "inbox".into(), None).unwrap();
    let video: Vec<u8> = (0..900_000u32).map(|i| (i % 253) as u8).collect();
    let stored = phone
        .attach_bytes(id.clone(), "Záznam 14.44.53.mov".into(), video.clone())
        .unwrap();
    let state = phone.attachment_state(stored.clone());
    assert!(state.here);
    assert_eq!(state.progress, Some(0.0), "the bar shows at once");
    // Not there yet: the message names the file, and nothing is opened.
    assert!(!tablet.attachment_state(stored.clone()).here);
    assert!(tablet
        .fetch_attachment(stored.clone())
        .contains("Záznam 14.44.53.mov is not on this device yet"));

    let until = |what: &str, done: &dyn Fn() -> bool| {
        for _ in 0..200 {
            for p in [&phone, &tablet] {
                p.cloud_sync_now();
                p.tick();
            }
            if done() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("{what} took too long");
    };
    until("the file", &|| tablet.attachment_state(stored.clone()).here);
    assert_eq!(
        std::fs::read(tablet.attachment_path(stored.clone())).unwrap(),
        video
    );
    assert_eq!(tablet.attachment_state(stored.clone()).label, None);
    until("the upload's end", &|| {
        phone.attachment_state(stored.clone()).label.as_deref() == Some("Uploaded")
    });
    // The storage sees neither the name nor the bytes.
    let pieces = || {
        let kept = kept.lock().unwrap();
        kept.keys().filter(|k| k.contains("/dolisty.files/")).count()
    };
    assert_eq!(pieces(), 5, "four pieces and the note that they are complete");
    for (path, (bytes, _)) in kept.lock().unwrap().iter() {
        assert!(!path.contains("14.44"));
        assert!(!bytes.windows(64).any(|w| w == &video[..64]));
    }
    // Taken off the task, it leaves the cloud as well.
    assert!(phone.detach(id, stored.clone()));
    until("the removal", &|| pieces() == 0);
}

#[test]
fn records_are_created_patched_and_deleted_as_json() {
    let (_d, app) = open();
    let pid = app
        .create_record(
            "project".into(),
            r##"{"name":"Garden","color":"#2e9e44"}"##.into(),
            "Add project".into(),
        )
        .unwrap();
    let sid = app
        .create_record(
            "section".into(),
            format!(r#"{{"name":"Spring","projectId":"{pid}"}}"#),
            "Add section".into(),
        )
        .unwrap();
    assert!(app.patch_record(
        "project".into(),
        pid.clone(),
        r#"{"name":"Allotment","isFavorite":true}"#.into(),
        "Rename".into()
    ));
    let data: serde_json::Value = serde_json::from_str(&app.data_json()).unwrap();
    let p = data["projects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == pid.as_str())
        .unwrap();
    assert_eq!(p["name"], "Allotment");
    assert_eq!(p["isFavorite"], true);
    // An empty section is still a column on the board.
    let cols = app.columns(
        format!("project:{pid}"),
        "section".into(),
        "default".into(),
        false,
        true,
    );
    assert!(cols
        .iter()
        .any(|c| c.target == format!("section:{sid}") && c.tasks.is_empty()));
    let id = app
        .add("Dig beds".into(), format!("project:{pid}"), None)
        .unwrap();
    assert!(app.drop_on(id.clone(), format!("section:{sid}")));
    let cols = app.columns(
        format!("project:{pid}"),
        "section".into(),
        "default".into(),
        false,
        true,
    );
    assert_eq!(
        cols.iter()
            .find(|c| c.target == format!("section:{sid}"))
            .unwrap()
            .tasks[0]
            .id,
        id
    );
    assert!(app.patch_record(
        "task".into(),
        id.clone(),
        r#"{"deadline":"2030-01-02","duration":90}"#.into(),
        "Edit".into()
    ));
    assert_eq!(
        app.task(id.clone()).unwrap().duration_label.as_deref(),
        Some("1h 30m")
    );
    assert!(app.delete_record("project".into(), pid, "Delete project".into()));
    // Its tasks move to the Inbox, as on the desktop.
    assert_eq!(app.task(id).unwrap().project_id, None);
    assert!(app.check_query("today & p1".into()).is_none());
    assert!(app.check_query("today & (".into()).is_some());
}

#[test]
fn undo_and_redo_every_change() {
    let (_d, app) = open();
    let id = app.add("Call Anna".into(), "inbox".into(), None).unwrap();
    app.set_title(id.clone(), "Call Bea".into());
    assert!(app.undo_info().can_undo);
    app.undo();
    assert_eq!(app.task(id.clone()).unwrap().title, "Call Anna");
    app.undo();
    assert!(app.task(id.clone()).is_none());
    app.redo();
    assert!(app.task(id).is_some());
}

#[test]
fn pasted_lists_focus_habits_stats_and_mind_maps() {
    let (_d, app) = open();
    assert!(app.is_outline("- Trip\n\t- Book train\n\t- Pack".into()));
    assert_eq!(
        app.add_pasted(
            "- Trip\n\t- Book train\n\t- Pack".into(),
            "inbox".into(),
            None
        ),
        3
    );
    let trip = app.tasks("inbox".into(), false)[0].tasks[0].clone();
    assert_eq!(trip.subtasks_total, 2);
    app.add_focus(Some(trip.id.clone()), 25);
    app.toggle(trip.id.clone());
    let st = app.stats(14);
    assert_eq!(st.focus_minutes, 25);
    assert_eq!((app.focus_length(true), app.focus_length(false)), (25, 5));
    assert!(app.patch_settings(r#"{"focusMinutes":50,"breakMinutes":0}"#.into()));
    assert_eq!((app.focus_length(true), app.focus_length(false)), (50, 1));
    assert_eq!(st.per_day.len(), 14);
    assert!(app
        .achievements()
        .iter()
        .any(|a| a.id == "first_task" && a.unlocked));
    let hid = app
        .create_record(
            "habit".into(),
            r#"{"name":"Read"}"#.into(),
            "Add habit".into(),
        )
        .unwrap();
    assert!(app.toggle_habit(hid.clone(), ops::today().format("%Y-%m-%d").to_string()));
    assert_eq!(app.habit_streak(hid), 1);
    let map: serde_json::Value =
        serde_json::from_str(&app.mind_map(trip.id.clone()).unwrap()).unwrap();
    assert_eq!(map["nodes"].as_array().unwrap().len(), 3);
    assert!(app.set_mind_map(trip.id.clone(), map.to_string()));
    assert!(app
        .import_file("list.txt".into(), "- Milk\n- Eggs".into())
        .contains('2'));
    assert!(app.export_as("outline".into()).contains("Milk"));
    assert!(app.export_as("ics".into()).contains("BEGIN:VCALENDAR"));
    let tpl = app.save_template("task".into(), trip.id).unwrap();
    assert!(app.use_template(tpl, "2030-01-01".into(), None).is_some());
    assert_eq!(app.palette().len(), 20);
}

#[test]
fn tags_are_renamed_deleted_and_combined() {
    let (_d, app) = open();
    app.add("Call Ann @work @phone".into(), "inbox".into(), None);
    app.add("Write report @work".into(), "inbox".into(), None);
    let both = app.columns(
        "query:@work & @phone".into(),
        "none".into(),
        "default".into(),
        false,
        false,
    );
    assert_eq!(both.iter().map(|c| c.tasks.len()).sum::<usize>(), 1);
    assert!(app.data_json().find("__query").is_none());
    assert!(app.rename_tag("phone".into(), "@calls".into()));
    assert!(app
        .tag_counts()
        .iter()
        .any(|t| t.name == "calls" && t.count == 1));
    assert!(app.delete_tag("work".into()));
    assert!(!app.tag_counts().iter().any(|t| t.name == "work"));
    assert_eq!(app.undo().as_deref().is_some(), true);
    assert!(app
        .tag_counts()
        .iter()
        .any(|t| t.name == "work" && t.count == 2));
}

#[test]
fn many_tasks_change_at_once_and_comments() {
    let (_d, app) = open();
    let a = app.add("One".into(), "inbox".into(), None).unwrap();
    let b = app.add("Two".into(), "inbox".into(), None).unwrap();
    assert_eq!(app.bulk(vec![a.clone(), b.clone()], "priority:1".into()), 2);
    let p = app.add_project("Home".into()).unwrap();
    assert_eq!(app.bulk(vec![a.clone()], format!("move:{p}/")), 1);
    assert_eq!(
        app.task(a.clone()).unwrap().project_id.as_deref(),
        Some(p.as_str())
    );
    assert_eq!(app.task(a.clone()).unwrap().priority, 1);
    assert_eq!(app.bulk(vec![a.clone(), b.clone()], "complete".into()), 2);
    assert!(app.task(b.clone()).unwrap().checked);
    app.undo();
    assert!(!app.task(b.clone()).unwrap().checked);
    assert!(app.add_comment(a.clone(), "Looks good".into(), "Mac".into()));
    assert!(app.data_json().contains("Looks good"));
    assert_eq!(app.bulk(vec![a, b], "delete".into()), 2);
    assert!(app.tasks("inbox".into(), false).is_empty());
}

#[test]
fn matrix_timeline_calendar_and_plan_my_day() {
    let (_d, app) = open();
    let a = app
        .add("Pay rent today p1".into(), "inbox".into(), None)
        .unwrap();
    let b = app.add("Read a book".into(), "inbox".into(), None).unwrap();
    let m = app.matrix("inbox".into());
    assert_eq!(m.len(), 4);
    assert!(m[0].tasks.iter().any(|t| t.id == a));
    assert!(m[3].tasks.iter().any(|t| t.id == b));
    assert!(app.matrix_drop(b.clone(), true, true));
    assert!(app.matrix("inbox".into())[0]
        .tasks
        .iter()
        .any(|t| t.id == b));
    let today = app.task(a.clone()).unwrap().due_date.unwrap();
    let start = app.week_start(today.clone());
    assert_eq!(app.timeline("inbox".into(), start.clone(), 35).len(), 2);
    assert!(app.timeline_drag(a.clone(), "end".into(), 2));
    let bar = app
        .timeline("inbox".into(), start.clone(), 35)
        .into_iter()
        .find(|x| x.id == a)
        .unwrap();
    assert!(bar.to > bar.from);
    assert_eq!(
        app.calendar("today".into(), start.clone(), "2999-01-01".into(), false)
            .len(),
        2
    );
    assert!(!app.plan_day().is_empty());
    assert!(app.plan_step(a.clone(), "tomorrow".into()));
    assert!(app.task(a).unwrap().due_date.unwrap() > today);
}

#[test]
fn assistant_lines_are_read_and_applied() {
    let (_d, app) = open();
    let a = app
        .add("Call the plumber".into(), "inbox".into(), None)
        .unwrap();
    let brief = app.assistant_brief(true, None);
    assert!(brief.contains("t1 | Call the plumber"));
    let lines = app.assistant_lines("Sure!\n/done t1\n+ Buy milk today\n/priority t9 p1".into());
    assert_eq!(lines.len(), 3);
    assert!(lines[0].ok && lines[1].ok && !lines[2].ok);
    assert!(app.assistant_apply("/done t1".into()));
    assert!(app.task(a).unwrap().checked);
    assert!(app.assistant_apply("+ Buy milk today".into()));
    assert!(app
        .tasks("today".into(), false)
        .iter()
        .any(|s| s.tasks.iter().any(|t| t.title == "Buy milk")));
    // Rescheduling, edits and subtasks.
    let b = app
        .add("Plan the trip".into(), "inbox".into(), None)
        .unwrap();
    assert!(app
        .assistant_brief(true, None)
        .contains("| Plan the trip |"));
    let r = app.assistant_brief(true, None);
    let r = r
        .lines()
        .find(|l| l.contains("| Plan the trip |"))
        .and_then(|l| l.strip_prefix("- "))
        .and_then(|l| l.split(' ').next())
        .unwrap()
        .to_string();
    let answer = format!(
        "/due {r} dec 24 9am\n/notes {r} Window seat\n/tag {r} @travel\n/subtask {r} Book flights p2\n/sort date"
    );
    let lines = app.assistant_lines(answer);
    assert_eq!(lines.len(), 4, "the phone apps have no /sort");
    assert!(lines.iter().all(|l| l.ok));
    for l in &lines {
        assert!(app.assistant_apply(l.text.clone()), "{}", l.text);
    }
    let t = app.task(b.clone()).unwrap();
    assert!(t.due_date.unwrap().ends_with("-12-24"));
    assert_eq!(t.notes, "Window seat");
    assert_eq!(t.tags, vec!["travel".to_string()]);
    assert!(app
        .assistant_brief(true, None)
        .contains(&format!("(subtask of {r}) Book flights")));
}

#[test]
fn delete_all_data_keeps_settings_and_stops_sync() {
    let (_d, app) = open();
    app.add("Call the plumber".into(), "inbox".into(), None)
        .unwrap();
    app.add_project("Work".into()).unwrap();
    let mut prefs = app.preferences();
    prefs.show_completed = true;
    app.set_preferences(prefs);
    app.clear_all();
    assert!(app
        .tasks("inbox".into(), true)
        .iter()
        .all(|s| s.tasks.is_empty()));
    assert!(app.data_json().contains("\"projects\":[]"));
    assert!(app.preferences().show_completed);
    assert!(!app.undo_info().can_undo);
}

/// Two devices sync through Dropbox, end to end, against the stand-in in
/// `Apple/Scripts/mock-dropbox.py` (CI starts it and sets
/// `DOLISTY_DROPBOX_TEST_SERVER`; skipped without it).
#[test]
fn two_devices_sync_through_dropbox() {
    if std::env::var("DOLISTY_DROPBOX_TEST_SERVER").is_err() {
        return;
    }
    let (_da, a) = open();
    let (_db, b) = open();
    for app in [&a, &b] {
        app.set_active(true);
        app.dropbox_sign_in_url();
        assert_eq!(
            app.dropbox_finish("test-code".into(), "maple-otter-42".into()),
            None
        );
    }
    a.add("Synced through Dropbox".into(), "inbox".into(), None)
        .unwrap();
    let seen = |app: &Dolisty, title: &str| {
        app.tasks("inbox".into(), false)
            .iter()
            .any(|s| s.tasks.iter().any(|t| t.title == title))
    };
    let mut ok = false;
    for _ in 0..120 {
        a.cloud_sync_now();
        a.tick();
        b.cloud_sync_now();
        b.tick();
        if seen(&b, "Synced through Dropbox") {
            ok = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    assert!(ok, "b never got the task: {:?}", b.cloud_info());
    b.add("And back again".into(), "inbox".into(), None)
        .unwrap();
    ok = false;
    for _ in 0..120 {
        b.cloud_sync_now();
        b.tick();
        a.cloud_sync_now();
        a.tick();
        if seen(&a, "And back again") {
            ok = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    assert!(ok, "a never got the task back: {:?}", a.cloud_info());

    // A file goes along, and leaves again with its task.
    let bytes: Vec<u8> = (0..1_500_000u32).map(|i| (i % 249) as u8).collect();
    let id = a.add("With a file".into(), "inbox".into(), None).unwrap();
    let stored = a
        .attach_bytes(id.clone(), "Plán č. 1.pdf".into(), bytes.clone())
        .unwrap();
    let mut state = b.attachment_state(stored.clone());
    for _ in 0..240 {
        a.tick();
        b.cloud_sync_now();
        b.tick();
        state = b.attachment_state(stored.clone());
        if state.here {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(state.here, "{state:?} {:?}", a.attachment_state(stored));
    assert_eq!(
        std::fs::read(b.attachment_path(stored.clone())).unwrap(),
        bytes
    );
}

#[test]
fn shared_pages_and_emails_land_in_the_inbox() {
    let (_d, app) = open();
    // A page from a browser: the title as it is, the link in the notes.
    let id = app
        .capture(
            Some("Plans for today #rust".into()),
            None,
            Some("https://example.com/post".into()),
        )
        .unwrap();
    let t = app.task(id).unwrap();
    assert_eq!(t.title, "Plans for today #rust");
    assert_eq!(t.notes, "https://example.com/post");
    assert!(t.due_date.is_none());
    // Chat text: read like quick add.
    let id = app
        .capture(None, Some("Call Anna p1\nabout the trip".into()), None)
        .unwrap();
    let t = app.task(id).unwrap();
    assert_eq!(
        (t.title.as_str(), t.priority, t.notes.as_str()),
        ("Call Anna", 1, "about the trip")
    );
    assert!(app.capture(None, Some(" ".into()), None).is_none());
}

#[test]
fn tasks_are_assigned_by_name() {
    let (_d, app) = open();
    app.set_your_name("Ondrej".into());
    let id = app
        .add("Book venue +anna #Party".into(), "inbox".into(), None)
        .unwrap();
    assert_eq!(
        app.task(id.clone()).unwrap().assignee.as_deref(),
        Some("Anna")
    );
    assert!(app.set_assignee(id.clone(), Some("ondrej".into())));
    assert_eq!(
        app.task(id.clone()).unwrap().assignee.as_deref(),
        Some("Ondrej")
    );
    assert_eq!(app.people(), vec!["Ondrej".to_string()]);
    assert!(app.set_assignee(id.clone(), None));
    assert_eq!(app.task(id).unwrap().assignee, None);
    // A share needs a passphrase long enough before it looks at the server.
    assert!(app
        .share_project(
            String::new(),
            "https://x/y.dolisty".into(),
            String::new(),
            String::new(),
            "short".into()
        )
        .is_some());
    assert!(app.shares().is_empty());
}

#[test]
fn projects_are_shared_and_joined_by_invitation() {
    let (_d, app) = open();
    app.set_your_name("Ondrej".into());
    app.add("Book venue #Party".into(), "inbox".into(), None).unwrap();
    let party = app
        .projects()
        .into_iter()
        .find(|p| p.name == "Party")
        .unwrap()
        .id;
    assert!(app.invite_to_project("nope".into()).is_none());
    let link = app.invite_to_project(party.clone()).unwrap();
    assert!(link.starts_with("https://dolisty.app/join#"));
    assert_eq!(app.invite_to_project(party.clone()), Some(link.clone()), "the same link again");
    let shares = app.shares();
    assert_eq!(shares.len(), 1);
    assert_eq!(shares[0].invitation.as_deref(), Some(link.as_str()));
    assert!(shares[0].members.contains(&"Ondrej".to_string()));

    let (_d2, other) = open();
    assert!(!other.is_invitation("hello".into()));
    assert!(other.is_invitation(format!("Join us: {link}")));
    assert!(other.join_invitation("hello".into()).is_some());
    assert_eq!(other.join_invitation(link.clone()), None);
    assert!(other.join_invitation(link).is_some(), "only once");
    assert_eq!(other.shares().len(), 1);
    other.stop_share(String::new());
    app.stop_share(party);
    assert!(app.shares().is_empty());
}

#[test]
fn organizing_follows_the_desktop_rules_and_undoes_in_one_step() {
    let (_dir, app) = open();
    let g = app.new_group("Work".into()).unwrap();
    assert!(app.new_group("  ".into()).is_none());
    let p = app
        .new_project("Launch".into(), Some("#123456".into()), g.clone())
        .unwrap();
    let groups = app.project_groups();
    assert_eq!(groups[0].id, dolisty::core::model::DEFAULT_GROUP);
    assert_eq!(
        groups.iter().find(|x| x.id == g).unwrap().project_ids,
        vec![p.clone()]
    );
    assert!(app.new_section(p.clone(), "Design".into()).is_some());
    assert!(app.new_section("nope".into(), "Design".into()).is_none());

    // All seven days is every day, as on the desktop.
    let h = app
        .new_habit("Read".into(), None, vec![0, 1, 2, 3, 4, 5, 6, 9])
        .unwrap();
    let data: serde_json::Value = serde_json::from_str(&app.data_json()).unwrap();
    let habit = data["habits"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["id"] == h.as_str())
        .unwrap();
    assert_eq!(habit["daysOfWeek"].as_array().unwrap().len(), 0);

    assert!(app.new_filter("Urgent".into(), "p1".into(), None).is_some());
    assert_eq!(app.undo().as_deref(), Some("Save filter"));
    let data: serde_json::Value = serde_json::from_str(&app.data_json()).unwrap();
    assert!(data["filters"].as_array().unwrap().is_empty());
}

/// Calendar sync from the phone, end to end. Needs a CalDAV server, so it
/// runs only when `DOLISTY_CALDAV_TEST` names one (see Native/tests/caldav.rs
/// for starting Radicale), such as `http://tester:secret@127.0.0.1:5232/`.
#[test]
fn calendar_sync_both_ways() {
    let Ok(url) = std::env::var("DOLISTY_CALDAV_TEST") else {
        return;
    };
    let (scheme, rest) = url.split_once("://").unwrap();
    let (auth, host) = rest.rsplit_once('@').unwrap();
    let (user, password) = auth.split_once(':').unwrap();
    let server = format!("{scheme}://{host}");
    let (_dir, app) = open();
    assert!(app.calendar_services().iter().any(|s| s.id == "google"));
    assert!(app.calendar_views().iter().any(|v| v.id == "upcoming"));

    // Sign in, make a calendar and sync Upcoming with it.
    let found = app.calendar_find(
        "other".into(),
        server.clone(),
        user.into(),
        password.into(),
        String::new(),
    );
    assert!(found.error.is_none(), "{:?}", found.error);
    let home = if found.home.is_empty() {
        server.clone()
    } else {
        found.home.clone()
    };
    let made = app.calendar_make(
        "other".into(),
        server.clone(),
        user.into(),
        password.into(),
        home,
        false,
    );
    assert!(made.error.is_none(), "{:?}", made.error);
    let cal = made.calendars[0].clone();
    let id = app
        .add("Dentist tomorrow 10am".into(), "inbox".into(), None)
        .unwrap();
    app.set_active(true);
    assert_eq!(
        app.calendar_add(
            "other".into(),
            server.clone(),
            user.into(),
            password.into(),
            cal.clone(),
            "upcoming".into(),
            false,
            true
        ),
        None
    );
    assert!(app
        .calendar_add(
            "other".into(),
            server.clone(),
            user.into(),
            String::new(),
            cal.clone(),
            "".into(),
            false,
            true
        )
        .is_some());
    let syncs = app.calendar_syncs();
    assert_eq!(syncs.len(), 1);
    assert_eq!(syncs[0].view_name, "Upcoming");
    assert!(syncs[0].running);

    // The task goes to the calendar.
    let wait = |what: &dyn Fn() -> bool| {
        let start = std::time::Instant::now();
        while start.elapsed() < std::time::Duration::from_secs(20) {
            app.tick();
            if what() {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        false
    };
    app.calendar_sync_now();
    assert!(
        wait(&|| app.calendar_syncs()[0].linked == 1),
        "{:?}",
        app.calendar_syncs()
    );

    // An event made in the calendar comes back as a task.
    let day = (Local::now() + Duration::days(2))
        .format("%Y%m%d")
        .to_string();
    let body = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//EN\r\nBEGIN:VEVENT\r\nUID:from-phone-test\r\nDTSTAMP:20260101T000000Z\r\nDTSTART;VALUE=DATE:{day}\r\nSUMMARY:Made in the calendar\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    let out = std::process::Command::new("curl")
        .args([
            "-s",
            "-o",
            "/dev/null",
            "-w",
            "%{http_code}",
            "-u",
            &format!("{user}:{password}"),
            "-X",
            "PUT",
            "-H",
            "Content-Type: text/calendar",
            "--data-binary",
            &body,
        ])
        .arg(format!("{}from-phone-test.ics", cal.url))
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).starts_with('2'));
    // Shown beside the tasks first…
    app.calendar_sync_now();
    assert!(wait(&|| app
        .calendar_sync_events()
        .contains("Made in the calendar")));
    // …and a task once every event is one.
    let mut o = app.calendar_options();
    o.events_as_tasks = true;
    app.set_calendar_options(o);
    app.calendar_sync_now();
    assert!(wait(&|| app
        .tasks("upcoming".into(), false)
        .iter()
        .flat_map(|s| s.tasks.iter())
        .any(|t| t.title == "Made in the calendar")));

    // Off screen, sync stops; removing forgets it.
    app.set_active(false);
    assert!(!app.calendar_syncs()[0].running);
    app.calendar_remove(syncs[0].id.clone());
    assert!(app.calendar_syncs().is_empty());
    assert!(app.task(id).is_some());
}

#[test]
fn wont_do_blockers_start_dates_and_archived_projects() {
    let (_d, app) = open();
    let quote = app.add("Get the quote".into(), "inbox".into(), None).unwrap();
    let sign = app.add("Sign the contract".into(), "inbox".into(), None).unwrap();
    assert!(app.add_blocker(sign.clone(), quote.clone()));
    assert!(!app.add_blocker(quote.clone(), sign.clone()), "a loop");
    let row = |id: &str| {
        app.tasks("inbox".into(), false)
            .into_iter()
            .flat_map(|g| g.tasks)
            .find(|t| t.id == id)
    };
    assert_eq!(
        row(&sign).unwrap().blocked_label.as_deref(),
        Some("Waits on: Get the quote")
    );
    let detail = app.task(sign.clone()).unwrap();
    assert_eq!(detail.blocked_by[0].title, "Get the quote");
    assert_eq!(app.task(quote.clone()).unwrap().blocking[0].id, sign);
    assert!(app.blocker_candidates(quote.clone(), String::new()).is_empty());

    // Won't do: out of the list, in the logbook, no karma.
    app.cancel(quote.clone());
    assert!(row(&quote).is_none());
    assert!(row(&sign).unwrap().blocked_label.is_none());
    assert!(app.tasks("logbook".into(), false)[0].tasks[0].cancelled);
    assert_eq!(app.stats(7).completed, 0);
    assert_eq!(app.stats(7).cancelled, 1);

    // A start date ahead hides it until then.
    let later = (ops::today() + Duration::days(3)).format("%Y-%m-%d").to_string();
    assert!(app.set_start(sign.clone(), Some(later.clone())));
    assert!(row(&sign).is_none());
    assert!(app
        .tasks("upcoming".into(), false)
        .into_iter()
        .flat_map(|g| g.tasks)
        .any(|t| t.id == sign && t.start_label.is_some()));
    assert_eq!(app.task(sign.clone()).unwrap().start_date, Some(later));

    // Archiving a project moves it to the end of the drawer.
    let moving = app.add("Pack boxes #Move".into(), "inbox".into(), None).unwrap();
    let project = app.task(moving.clone()).unwrap().project_id.unwrap();
    assert!(app.archive_project(project.clone(), true));
    assert!(app.project_archived(project.clone()));
    let lists = app.lists();
    assert!(lists.iter().any(|l| l.kind == "archived" && l.name == "Move"));
    assert!(!lists.iter().any(|l| l.kind == "project" && l.name == "Move"));
    assert!(app.projects().is_empty());
    assert!(app.task(moving).unwrap().archived_project);
    assert!(app.archive_project(project, false));
}

#[test]
fn app_lock_encrypts_the_file_and_opens_with_the_passcode() {
    let (dir, app) = open();
    let path: String = dir.path().to_string_lossy().into();
    app.add("Secret plan".into(), "inbox".into(), None).unwrap();
    assert!(!app.lock_enabled());
    assert!(app.set_passcode(None, Some("12".into())).is_some());
    assert_eq!(app.set_passcode(None, Some("2468".into())), None);
    assert!(app.lock_enabled());
    assert!(app.check_passcode("2468".into()));
    assert!(!app.check_passcode("0000".into()));
    let raw = std::fs::read(dir.path().join("data.json")).unwrap();
    assert!(!String::from_utf8_lossy(&raw).contains("Secret plan"));
    assert!(data_locked(path.clone()));
    drop(app);
    assert!(open_locked(path.clone(), "Test".into(), false, "1111".into()).is_none());
    let app = open_locked(path.clone(), "Test".into(), false, "2468".into()).unwrap();
    assert!(app.data_json().contains("Secret plan"));
    // Turning it off needs the passcode.
    assert!(app.set_passcode(Some("0000".into()), None).is_some());
    assert_eq!(app.set_passcode(Some("2468".into()), None), None);
    assert!(!data_locked(path));
}

#[test]
fn weekly_review_lists_its_steps_and_finishes() {
    let (_dir, app) = open();
    app.add("Call Anna".into(), "inbox".into(), None).unwrap();
    app.add("Pay bill yesterday #Home".into(), "inbox".into(), None).unwrap();
    let info = app.review();
    assert!(info.due);
    assert_eq!(info.steps.len(), 7);
    assert_eq!(info.steps[0].id, "inbox");
    assert_eq!(info.steps[0].tasks[0].title, "Call Anna");
    assert_eq!(info.steps[2].tasks[0].title, "Pay bill");
    let projects = &info.steps[4].projects;
    assert_eq!(projects.iter().find(|p| p.name == "Home").unwrap().overdue, 1);
    app.finish_review();
    assert!(!app.review().due);
    app.set_review_day(1);
    assert_eq!(app.review().review_day, 1);
}
