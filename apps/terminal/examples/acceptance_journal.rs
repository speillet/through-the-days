//! Creates a synthetic journal for the manual acceptance of `diary` (task 8.1 of
//! add-terminal-journal), so no real journal is ever used: a data folder with entries in French,
//! Japanese and English, joined emoji, a long entry, writing the terminal shows read-only,
//! check-in answers and weekly notes, a backup folder and a backup plan.
//!
//! ```sh
//! cargo run -p through-the-days-terminal --example acceptance_journal -- <folder> [--remember]
//! ```
//!
//! `<folder>` must be empty or missing. The journal is written to `<folder>/data`, the backups
//! go to `<folder>/Backups`, and the plan remembers the passphrase in Keychain only with
//! `--remember`. Every date is counted back from today's journal date in Europe/Paris, the
//! default time zone. All content is fictional.

use chrono::{Days, NaiveDate, Utc};
use journal_core::{Action, BackupPlan, Entry, Journal, Preferences, Slot, Win};
use serde_json::{Value, json};
use std::{env, error::Error, fs, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(folder) => {
            println!("{}", folder.join("data").display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("acceptance_journal: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<PathBuf, Box<dyn Error>> {
    let mut arguments = env::args().skip(1);
    let folder = PathBuf::from(arguments.next().ok_or("give an empty folder")?);
    let remember = arguments.next().as_deref() == Some("--remember");
    if folder.exists() && fs::read_dir(&folder)?.next().is_some() {
        return Err(format!("{} is not empty", folder.display()).into());
    }
    let data = folder.join("data");
    let backups = folder.join("Backups");
    fs::create_dir_all(&data)?;
    fs::create_dir_all(&backups)?;
    let journal = Journal::open(&data.join("journal.sqlite"))?;
    journal.set_preferences(&Preferences::default())?;
    let today: NaiveDate = Preferences::default().journal_date(Utc::now())?.parse()?;
    let day = |back: u64| -> Result<String, Box<dyn Error>> {
        Ok(today
            .checked_sub_days(Days::new(back))
            .ok_or("date out of range")?
            .to_string())
    };

    // Today, Morning: French, a quotation, a list and joined emoji, with check-in answers.
    let mut morning = Entry::draft(&day(0)?, Slot::Morning);
    morning.document = json!({"type": "doc", "content": [
        paragraph("Une journée tranquille à Lyon : café, ça va, et un peu de pluie. 👩‍💻 au travail."),
        {"type": "blockquote", "content": [paragraph("« Petit à petit, l’oiseau fait son nid. »")]},
        {"type": "bulletList", "content": [
            {"type": "listItem", "content": [paragraph("finir le brouillon")]},
            {"type": "listItem", "content": [paragraph("appeler Léa")]}
        ]}
    ]});
    morning.mood = Some(7);
    morning.energy = Some(5);
    morning.emotion = "calm".to_owned();
    morning.another_emotion = "apaisée 🌿".to_owned();
    morning.reflection.intention = "Rester présente".to_owned();
    morning.actions = vec![Action {
        id: "acceptance-action".to_owned(),
        text: "Marche au parc".to_owned(),
        category: "walking".to_owned(),
    }];
    journal.save(morning)?;

    // Yesterday, Evening: Japanese, a difficulty and a small win.
    let mut evening = Entry::draft(&day(1)?, Slot::Evening);
    evening.document = json!({"type": "doc", "content": [
        paragraph("今日は公園を散歩した。桜はまだ咲いていない。"),
        paragraph("Then a quiet evening with tea.")
    ]});
    evening.mood = Some(4);
    evening.energy = Some(3);
    evening.reflection.difficulty = "Fatigue en fin de journée".to_owned();
    evening.wins = vec![Win {
        id: "acceptance-win".to_owned(),
        text: "Fini le brouillon".to_owned(),
        origin: "manual".to_owned(),
        include_in_insights: true,
    }];
    journal.save(evening)?;

    // Three days ago, Morning: a long entry, to scroll and to read in a narrow window.
    let mut long = Entry::draft(&day(3)?, Slot::Morning);
    long.title = "A long morning".to_owned();
    long.document = json!({"type": "doc", "content": (1..=40)
        .map(|number| paragraph(&format!(
            "Paragraph {number}. The light came slowly over the roofs, and the list for the day grew shorter as the coffee cooled; nothing urgent, only small steps, one after another."
        )))
        .collect::<Vec<Value>>()});
    journal.save(long)?;

    // Five days ago, Evening: bold that starts with a space, as another editor may store it.
    // The terminal cannot reproduce it exactly, so it shows this writing read-only.
    let mut desktop = Entry::draft(&day(5)?, Slot::Evening);
    desktop.document = json!({"type": "doc", "content": [{"type": "paragraph", "content": [
        {"type": "text", "text": "Written in the desktop app with"},
        {"type": "text", "text": " bold that starts with a space", "marks": [{"type": "bold"}]},
        {"type": "text", "text": "."}
    ]}]});
    desktop.energy = Some(6);
    journal.save(desktop)?;

    journal.save_weekly_notes(
        &day(0)?,
        "Une semaine calme, avec des notes fictives. 🌿",
        0,
    )?;

    BackupPlan {
        folder: Some(backups),
        remember,
        ..BackupPlan::default()
    }
    .store(&data.join("backup-plan.json"))?;
    Ok(folder)
}

fn paragraph(text: &str) -> Value {
    json!({"type": "paragraph", "content": [{"type": "text", "text": text}]})
}
