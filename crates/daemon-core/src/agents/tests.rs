use super::{Citation, Command, Recipe, Step};

mod catalog;
mod check;

/// A recipe that passes the check, for the rejection cases to break one field at a time.
fn sound() -> Recipe {
    super::CODEX
}

const PAGE: Citation = Citation {
    page: "https://vendor.example/docs",
    read_on: "2026-11-18",
    verified: true,
};

fn leak<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

/// `sound()` with one extra install step `program arguments...` at the end.
fn with_step(program: &str, arguments: &[&str]) -> Recipe {
    let arguments: Vec<&'static str> = arguments
        .iter()
        .map(|argument| leak((*argument).to_owned()).as_str())
        .collect();
    let step = Step::Run(Command {
        program: leak(program.to_owned()).as_str(),
        arguments: leak(arguments).as_slice(),
        citation: PAGE,
    });
    let mut steps = sound().install.to_vec();
    steps.push(step);
    Recipe {
        install: leak(steps).as_slice(),
        ..sound()
    }
}
