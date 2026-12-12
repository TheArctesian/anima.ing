//! The report of a child at the end of each turn (THR-068), in a fixed form: what is now true,
//! what is not done or not verified, and the branch or the pull request. The child writes the
//! form as the end of its last message; the runner reads it from there, so each turn that ends
//! has one report, also when the child forgot the form.

use super::envelope::cut;

/// What a child reads at the end of its brief: the form of its report.
pub const FORM: &str = "At the end of each turn, end your last message with your report to the thread that started you, in this form:\nNow true: <what is now true>\nNot done or not verified: <what is not done or not verified, or none>\nBranch or pull request: <the branch or the pull request, or none>\nAnima sends it to that thread by itself; do not send it with a tool.";

/// The most bytes of the last message that a report without the form keeps.
const MOST_UNFORMED: usize = 2_000;

/// The three parts of the form, in their order.
const LABELS: [&str; 3] = [
    "now true:",
    "not done or not verified:",
    "branch or pull request:",
];

/// The words that say that nothing is left to do.
const NOTHING: [&str; 6] = ["none", "nothing", "-", "n/a", "no", "none."];

/// The report of one turn, read from the last message of the child.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    parts: [Option<String>; 3],
}

impl Report {
    /// The report in `message`: the last part of each label that it holds.
    #[must_use]
    pub fn of(message: &str) -> Self {
        let mut report = Self::default();
        let mut at: Option<usize> = None;
        for line in message.lines() {
            let bare = line
                .trim()
                .trim_start_matches(['#', '*', '-', ' ', '>'])
                .trim_start();
            let label = LABELS.iter().position(|label| {
                bare.get(..label.len())
                    .is_some_and(|head| head.eq_ignore_ascii_case(label))
            });
            if let Some(found) = label {
                let rest = bare[LABELS[found].len()..].trim().trim_matches('*').trim();
                report.parts[found] = Some(rest.to_owned());
                at = Some(found);
            } else if let Some(open) = at.and_then(|part| report.parts[part].as_mut())
                && !line.trim().is_empty()
            {
                if !open.is_empty() {
                    open.push('\n');
                }
                open.push_str(line.trim_end());
            }
        }
        report
    }

    /// Whether the message held each part of the form.
    #[must_use]
    pub fn formed(&self) -> bool {
        self.parts.iter().all(Option::is_some)
    }

    /// Whether the child said that it is done: the form is whole and nothing is left.
    #[must_use]
    pub fn claims_done(&self) -> bool {
        self.formed()
            && self.parts[1]
                .as_deref()
                .is_some_and(|left| NOTHING.contains(&left.trim().to_lowercase().as_str()))
    }

    /// The text of the report for its envelope; `message` is the last message of the turn,
    /// kept in part when the form is not whole.
    #[must_use]
    pub fn text(&self, message: Option<&str>) -> String {
        if self.formed() {
            return LABELS
                .iter()
                .zip(&self.parts)
                .map(|(label, part)| {
                    format!(
                        "{}{} {}",
                        label[..1].to_uppercase(),
                        &label[1..],
                        part.as_deref().unwrap_or_default()
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
        }
        match message.filter(|message| !message.trim().is_empty()) {
            Some(message) => {
                let (kept, was_cut) = cut(message, MOST_UNFORMED);
                let more = if was_cut { "\n[cut]" } else { "" };
                format!(
                    "The child ended its turn with no report in the form. The end of its last message:\n{kept}{more}"
                )
            }
            None => {
                "The child ended its turn with no report in the form and no message.".to_owned()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Report;
    use proptest::prelude::*;

    #[test]
    fn thr_068_the_form_at_the_end_of_the_message_is_the_report() {
        let message = "I fixed it.\n\n**Now true:** the test passes\nand the docs say so\nNot done or not verified: none\n## Branch or pull request: fix/a";
        let report = Report::of(message);
        assert!(report.formed());
        assert!(report.claims_done());
        assert_eq!(
            report.text(Some(message)),
            "Now true: the test passes\nand the docs say so\nNot done or not verified: none\nBranch or pull request: fix/a"
        );
    }

    #[test]
    fn thr_068_a_report_with_work_left_does_not_claim_done() {
        let report = Report::of(
            "Now true: half\nNot done or not verified: the macOS build\nBranch or pull request: none",
        );
        assert!(report.formed());
        assert!(!report.claims_done());
    }

    #[test]
    fn thr_068_a_turn_with_no_form_still_has_a_report_that_says_so() {
        let report = Report::of("Now true: something");
        assert!(!report.formed());
        assert!(!report.claims_done());
        let text = report.text(Some(&"x".repeat(5_000)));
        assert!(text.starts_with("The child ended its turn with no report in the form."));
        assert!(text.ends_with("[cut]"));
        assert!(Report::of("").text(None).contains("no message"));
    }

    proptest! {
        #[test]
        fn thr_068_any_message_reads_as_a_report_without_a_panic(message in any::<String>()) {
            let report = Report::of(&message);
            let text = report.text(Some(&message));
            prop_assert!(!text.is_empty());
            prop_assert!(!report.claims_done() || report.formed());
        }
    }
}
