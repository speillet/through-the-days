//! Shared permission-aware text fields from the journal aggregate (D-017).
use crate::{Entry, document_text};

/// Field IDs are stable source identities, while labels are first-party English copy.
pub(crate) fn fields(entry: &Entry) -> Vec<(String, String, String)> {
    let r = &entry.reflection;
    let mut fields: Vec<_> = [
        ("title", "Title", entry.title.clone()),
        ("writing", "Writing", document_text(&entry.document)),
        ("intention", "Today's intention", r.intention.clone()),
        ("proudOf", "What I'm proud of", r.proud_of.clone()),
        ("difficulty", "Main difficulty", r.difficulty.clone()),
        ("nextStep", "Next small step", r.next_step.clone()),
        ("helped", "What helped", r.helped.clone()),
        ("learned", "What I learned", r.learned.clone()),
        (
            "anotherEmotion",
            "Your emotion word",
            entry.another_emotion.clone(),
        ),
    ]
    .into_iter()
    .map(|(id, label, text)| (id.into(), label.into(), text))
    .collect();
    fields.extend(entry.actions.iter().map(|a| {
        (
            format!("action:{}", a.id),
            "Reported action".into(),
            a.text.clone(),
        )
    }));
    fields.extend(
        entry
            .wins
            .iter()
            .filter(|w| w.include_in_insights)
            .map(|w| (format!("win:{}", w.id), "Small win".into(), w.text.clone())),
    );
    fields
}
