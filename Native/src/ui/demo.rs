//! Sample data for screenshots, the UI tests and a first look at the app
//! (`DOLISTY_DEMO=1`). Nothing here touches the saved file.

use crate::core::model::*;
use crate::core::ops::AddContext;
use crate::core::parser;
use chrono::{Duration, Local, NaiveDateTime, TimeZone, Utc};

/// A small, lived-in workspace as it would look at `now`.
pub fn data(now: NaiveDateTime) -> AppData {
    let mut d = AppData::default();
    let work = d.add_group("Work");
    let launch = d.add_project("Launch", &work);
    let website = d.add_project("Website", &work);
    let home = d.add_project("Home", DEFAULT_GROUP);
    let reading = d.add_project("Reading", DEFAULT_GROUP);
    let design = d.add_section(&launch, "Design");
    let build = d.add_section(&launch, "Build");

    let add = |d: &mut AppData,
               text: &str,
               project: Option<&str>,
               section: Option<&str>,
               parent: Option<&str>|
     -> String {
        let ctx = AddContext {
            project_id: project.map(str::to_string),
            section_id: section.map(str::to_string),
            parent_id: parent.map(str::to_string),
            ..AddContext::default()
        };
        d.add_parsed(parser::parse(text, now), &ctx)
            .unwrap_or_default()
    };

    add(
        &mut d,
        "Reply to Mira about the venue yesterday p2",
        None,
        None,
        None,
    );
    add(
        &mut d,
        "Book dentist appointment today 15:30",
        None,
        None,
        None,
    );
    add(
        &mut d,
        "Water the plants every 3 days @home",
        Some(&home),
        None,
        None,
    );
    add(
        &mut d,
        "Pay electricity bill tomorrow p1 @bills",
        Some(&home),
        None,
        None,
    );
    add(
        &mut d,
        "!Wifi guest password is on the fridge",
        Some(&home),
        None,
        None,
    );

    let brand = add(
        &mut d,
        "Finish the brand book today p1 @design",
        Some(&launch),
        Some(&design),
        None,
    );
    add(&mut d, "Pick the final red", None, None, Some(&brand));
    add(&mut d, "Export the icon set", None, None, Some(&brand));
    let third = add(&mut d, "Write the voice chapter", None, None, Some(&brand));
    add(
        &mut d,
        "App icon in three sizes tomorrow p2 @design",
        Some(&launch),
        Some(&design),
        None,
    );
    add(
        &mut d,
        "Port the board view next monday p2",
        Some(&launch),
        Some(&build),
        None,
    );
    add(
        &mut d,
        "Windows installer friday p3 @release",
        Some(&launch),
        Some(&build),
        None,
    );
    add(
        &mut d,
        "Weekly review every friday 16:00",
        Some(&launch),
        None,
        None,
    );

    add(
        &mut d,
        "Register the domain in 3 days p3",
        Some(&website),
        None,
        None,
    );
    add(
        &mut d,
        "Draft the landing page copy next week @writing",
        Some(&website),
        None,
        None,
    );
    add(
        &mut d,
        "Finish \"The Design of Everyday Things\" @books",
        Some(&reading),
        None,
        None,
    );
    add(&mut d, "Buy oat milk today @errands", None, None, None);

    if let Some(t) = d.task_mut(&brand) {
        t.notes = "## Scope\n\n- Logo and **construction grid**\n- Colour and type\n- Name research\n\nShare the link once the `dolisty` wordmark is final.".into();
        t.comments.push(Comment {
            text: "Keep the tick breaking out of the ring.".into(),
            ..Comment::default()
        });
    }
    let stamp = |at: NaiveDateTime| {
        Local
            .from_local_datetime(&at)
            .earliest()
            .map(|t| t.with_timezone(&Utc))
            .unwrap_or_else(Utc::now)
    };
    d.toggle(&third, now);
    // A week of finished work, so Karma has something to show.
    let per_day = [3, 5, 2, 6, 4, 5, 2];
    let done = [
        "Sketch logo options",
        "Clear the inbox",
        "Call the bank",
        "Order new chair",
        "Review pull request",
        "Plan the week",
        "Back up the laptop",
    ];
    for (back, count) in per_day.iter().enumerate() {
        for i in 0..*count {
            let at = now - Duration::days(back as i64) - Duration::minutes(30 * i as i64 + 5);
            let name = done[(back + i) % done.len()];
            d.action_logs.push(ActionLog {
                action_type: "completed".into(),
                task_name: name.into(),
                timestamp: stamp(at),
                ..ActionLog::default()
            });
        }
    }
    for log in d
        .action_logs
        .iter_mut()
        .filter(|l| l.action_type == "created")
    {
        log.timestamp = stamp(now - Duration::hours(3));
    }
    d.action_logs.sort_by_key(|l| l.timestamp);
    crate::core::karma::unlock_new(&mut d, now.date());
    d
}
