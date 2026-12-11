//! Intentional annotations; no text matching, event inference or provider access.
use crate::{Error, model::parse_date};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub kind: Option<TagKind>,
    pub aliases: Vec<String>,
    pub favourite: bool,
    pub merged_into: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TagKind {
    Topic,
    Activity,
    Context,
    Strategy,
    Project,
}

impl Tag {
    pub fn new(name: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            kind: None,
            aliases: Vec::new(),
            favourite: false,
            merged_into: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum TagTarget {
    Entry { id: String },
    Date { date: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TagAnnotation {
    pub tag_id: String,
    pub target: TagTarget,
    pub origin: TagOrigin,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<KeywordTagProvenance>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TagOrigin {
    Manual,
    LexicalRule,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeywordTagProvenance {
    pub keyword_id: String,
    pub keyword_revision: u32,
    pub entry_revision: u32,
    pub method: super::keywords::KeywordMethod,
    pub field: String,
    pub start_offset: usize,
    pub end_offset: usize,
    pub explanation: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TagLibrary {
    pub revision: u32,
    pub tags: Vec<Tag>,
    pub annotations: Vec<TagAnnotation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum TagChange {
    Save {
        tag: Tag,
    },
    CreateAndAssign {
        tag: Tag,
        target: TagTarget,
    },
    Merge {
        from_id: String,
        into_id: String,
    },
    Assign {
        tag_id: String,
        target: TagTarget,
        assigned: bool,
    },
}

impl TagTarget {
    pub(crate) fn validate(&self) -> Result<(), Error> {
        match self {
            Self::Entry { id } if uuid::Uuid::parse_str(id).is_ok() => Ok(()),
            Self::Date { date } if date.len() == 10 => parse_date(date).map(|_| ()),
            _ => Err(Error::Document),
        }
    }
    pub(crate) fn matches(&self, id: &str, date: &str) -> bool {
        match self {
            Self::Entry { id: target } => target == id,
            Self::Date { date: target } => target == date,
        }
    }
}

impl TagLibrary {
    pub fn resolve(&self, id: &str) -> Option<&Tag> {
        let mut current = id;
        for _ in 0..=self.tags.len() {
            let tag = self.tags.iter().find(|tag| tag.id == current)?;
            match &tag.merged_into {
                Some(next) => current = next,
                None => return Some(tag),
            }
        }
        None
    }
    pub fn matches(&self, tag_id: &str, entry_id: &str, date: &str) -> bool {
        let Some(tag) = self.resolve(tag_id) else {
            return false;
        };
        self.annotations.iter().any(|a| {
            a.target.matches(entry_id, date)
                && self
                    .resolve(&a.tag_id)
                    .is_some_and(|resolved| resolved.id == tag.id)
        })
    }
    pub(crate) fn validate(&self) -> Result<(), Error> {
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for tag in &self.tags {
            if uuid::Uuid::parse_str(&tag.id).is_err()
                || !ids.insert(&tag.id)
                || self.resolve(&tag.id).is_none()
            {
                return Err(Error::Document);
            }
            for name in std::iter::once(&tag.name).chain(tag.aliases.iter()) {
                if name.trim() != name
                    || name.is_empty()
                    || name.chars().count() > 80
                    || name.chars().any(char::is_control)
                {
                    return Err(Error::Document);
                }
                // Repeated aliases of the same tag are harmless; names of active tags are unambiguous.
                if tag.merged_into.is_none() {
                    let key = name.to_lowercase();
                    names.insert((key, tag.id.clone()));
                }
            }
        }
        let mut owners = std::collections::HashMap::new();
        for (name, id) in names {
            if owners.insert(name, id.clone()).is_some_and(|old| old != id) {
                return Err(Error::Document);
            }
        }
        let mut annotations = HashSet::new();
        for a in &self.annotations {
            a.target.validate()?;
            match (&a.origin, &a.provenance, &a.target) {
                (TagOrigin::Manual, None, _) => {}
                (TagOrigin::LexicalRule, Some(p), TagTarget::Entry { .. })
                    if uuid::Uuid::parse_str(&p.keyword_id).is_ok()
                        && p.keyword_revision > 0
                        && p.entry_revision > 0
                        && p.start_offset < p.end_offset
                        && !p.field.is_empty()
                        && !p.explanation.trim().is_empty()
                        && p.explanation.chars().count() <= 512 => {}
                _ => return Err(Error::Document),
            }
            if self.resolve(&a.tag_id).is_none()
                || !annotations.insert(serde_json::to_string(&(a.tag_id.as_str(), &a.target))?)
            {
                return Err(Error::Document);
            }
        }
        Ok(())
    }
    pub(crate) fn apply(&mut self, change: TagChange) -> Result<(), Error> {
        match change {
            TagChange::CreateAndAssign { tag, target } => {
                if self.tags.iter().any(|old| old.id == tag.id) {
                    return Err(Error::Conflict);
                }
                let tag_id = tag.id.clone();
                self.apply(TagChange::Save { tag })?;
                self.apply(TagChange::Assign {
                    tag_id,
                    target,
                    assigned: true,
                })?;
            }
            TagChange::Save { mut tag } => {
                if tag.merged_into.is_some() {
                    return Err(Error::Document);
                }
                tag.name = tag.name.trim().to_owned();
                tag.aliases = tag
                    .aliases
                    .iter()
                    .map(|name| name.trim().to_owned())
                    .filter(|name| !name.is_empty())
                    .collect();
                if let Some(previous) = self.tags.iter_mut().find(|old| old.id == tag.id) {
                    if previous.merged_into.is_some() {
                        return Err(Error::NotFound);
                    }
                    if previous.name != tag.name && !tag.aliases.contains(&previous.name) {
                        tag.aliases.push(previous.name.clone());
                    }
                    *previous = tag;
                } else {
                    self.tags.push(tag);
                }
            }
            TagChange::Merge { from_id, into_id } => {
                let from = self.resolve(&from_id).ok_or(Error::NotFound)?.clone();
                let into = self.resolve(&into_id).ok_or(Error::NotFound)?.id.clone();
                if from.id == into {
                    return Err(Error::Document);
                }
                for tag in &mut self.tags {
                    if tag.id == from.id {
                        tag.merged_into = Some(into.clone());
                    }
                    if tag.id == into {
                        tag.aliases
                            .extend(std::iter::once(from.name.clone()).chain(from.aliases.clone()));
                        tag.favourite |= from.favourite;
                    }
                }
            }
            TagChange::Assign {
                tag_id,
                target,
                assigned,
            } => {
                let id = self.resolve(&tag_id).ok_or(Error::NotFound)?.id.clone();
                let removing: Vec<_> = self
                    .annotations
                    .iter()
                    .map(|a| {
                        a.target == target
                            && self.resolve(&a.tag_id).is_some_and(|tag| tag.id == id)
                    })
                    .collect();
                if !assigned {
                    let mut index = 0;
                    self.annotations.retain(|_| {
                        let keep = !removing[index];
                        index += 1;
                        keep
                    });
                } else if !removing.contains(&true) {
                    self.annotations.push(TagAnnotation {
                        tag_id: id,
                        target,
                        origin: TagOrigin::Manual,
                        provenance: None,
                    });
                }
            }
        }
        self.validate()
    }
}
