//! Resolve an explicit CLI skill choice against the selected thread's catalog.

use std::path::Path;

use agent_threads::control::{Action, Outcome};
use agent_threads::drive::{ChosenSkill, SkillRow};
use uuid::Uuid;

use super::{Failure, RunnerLink, accepted};
use crate::failure::Hint;

const MOST_SKILLS: usize = 16;

pub(super) fn name(value: &str) -> Result<String, String> {
    if value.is_empty()
        || value.len() > 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b":_-".contains(&byte))
    {
        return Err(
            "use a skill name of 1 to 64 letters, digits, colons, underscores or hyphens".into(),
        );
    }
    Ok(value.to_owned())
}

pub(super) async fn resolve(
    link: &mut RunnerLink,
    thread: Uuid,
    names: &[String],
) -> Result<Vec<ChosenSkill>, Failure> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    if names.len() > MOST_SKILLS
        || names
            .iter()
            .enumerate()
            .any(|(index, name)| names[..index].contains(name))
    {
        return Err(usage(
            "Choose up to 16 skills and give each name once.".into(),
        ));
    }
    let action = Action::Commands {
        thread: Some(thread),
        program: None,
        folder: None,
    };
    let Outcome::Commands { lists, pending } = accepted(link.call(action).await?)? else {
        return Err(usage(
            "The runner did not return a skill catalog for this thread.".into(),
        ));
    };
    if pending {
        return Err(usage("The runner is loading the thread’s skill catalog. Try the command again when the catalog is available.".into()));
    }
    names
        .iter()
        .map(|name| choose(&lists.skills, name))
        .collect()
}

fn choose(lists: &[SkillRow], name: &str) -> Result<ChosenSkill, Failure> {
    let mut candidates = lists.iter().filter(|skill| {
        skill.name == name
            && matches!(skill.scope.as_str(), "repo" | "system")
            && Path::new(&skill.path).is_absolute()
            && Path::new(&skill.path)
                .file_name()
                .is_some_and(|file| file == "SKILL.md")
    });
    let chosen = candidates
        .next()
        .ok_or_else(|| usage(format!("This thread has no eligible skill named {name}.")))?;
    if candidates.any(|other| other.path != chosen.path) {
        return Err(usage(format!(
            "This thread has more than one eligible skill named {name}."
        )));
    }
    Ok(ChosenSkill {
        name: chosen.name.clone(),
        path: chosen.path.clone(),
    })
}

fn usage(message: String) -> Failure {
    Failure::Usage {
        message,
        hint: Some(Hint::say(
            "Run anima code commands --thread <thread> to see the catalog.",
        )),
    }
}
