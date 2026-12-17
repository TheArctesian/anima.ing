//! The person at a shell: `anima` signed in with one token, pointed at one `FakeHub`.

use super::fake_hub::FakeHub;
use super::{Anima, Outcome};

pub struct Operator {
    anima: Anima,
    origin: String,
}

impl FakeHub {
    /// `anima` signed in with `token` and pointed at this hub.
    pub fn operator(&self, token: &str) -> Operator {
        Operator {
            anima: Anima::new().with("ANIMA_TOKEN", token),
            origin: self.origin.clone(),
        }
    }
}

impl Operator {
    /// Runs the command `line` against the hub. A word between single quotes may hold spaces.
    pub async fn run(&self, line: &str) -> Outcome {
        self.run_with_input(line, "").await
    }

    /// Runs the command `line` with `input` on standard input.
    pub async fn run_with_input(&self, line: &str, input: &str) -> Outcome {
        let mut words = words(line);
        words.extend(["--hub".to_owned(), self.origin.clone()]);
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        self.anima.run_with_input(&words, input).await
    }
}

fn words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    for (index, part) in line.split('\'').enumerate() {
        if index % 2 == 1 {
            words.push(part.to_owned());
        } else {
            words.extend(part.split_whitespace().map(str::to_owned));
        }
    }
    words
}
