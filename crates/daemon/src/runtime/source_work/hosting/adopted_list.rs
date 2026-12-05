//! When a claim carries the list of adopted projects (K10 Section 7, "The adopted list").
use std::time::Duration;

use anima_applications_wire::AdoptedList;
use daemon_core::wire::RefusalCode;
use tokio::time::Instant;

use crate::hub::answer::Answer;

/// The daemon asks the program at most once a minute.
const ASK_EVERY: Duration = Duration::from_secs(60);
/// It sends an unchanged list again at least hourly, and a refused one no sooner.
const RESEND_EVERY: Duration = Duration::from_secs(3600);

#[derive(Default)]
pub(super) struct AdoptedReport {
    known: Option<AdoptedList>,
    asked_at: Option<Instant>,
    accepted: Option<(AdoptedList, Instant)>,
    refused: Option<(AdoptedList, Instant)>,
}

impl AdoptedReport {
    /// True when the program is due to be asked again.
    pub(super) fn ask_due(&self, now: Instant) -> bool {
        self.asked_at
            .is_none_or(|at| now.saturating_duration_since(at) >= ASK_EVERY)
    }

    /// Keep what the program said; an error keeps the last list.
    pub(super) fn asked(&mut self, list: Option<AdoptedList>, now: Instant) {
        self.asked_at = Some(now);
        if list.is_some() {
            self.known = list;
        }
    }

    /// The list that the next claim carries, if any.
    pub(super) fn due(&self, now: Instant) -> Option<AdoptedList> {
        let list = self.known.as_ref()?;
        let recent = |held: &Option<(AdoptedList, Instant)>| {
            held.as_ref().is_some_and(|(sent, at)| {
                sent == list && now.saturating_duration_since(*at) < RESEND_EVERY
            })
        };
        (!recent(&self.accepted) && !recent(&self.refused)).then(|| list.clone())
    }

    /// Record the hub's answer to a claim that carried `list`.
    pub(super) fn answered<T>(&mut self, list: AdoptedList, answer: &Answer<T>, now: Instant) {
        match answer {
            Answer::Accepted(_) => {
                self.accepted = Some((list, now));
                self.refused = None;
            }
            Answer::Refused(RefusalCode::Malformed | RefusalCode::TooLarge) => {
                self.refused = Some((list, now));
            }
            _ => (),
        }
    }

    /// Applications is off: the hub forgets the list, so the next claim with it on sends it.
    pub(super) fn forget(&mut self) {
        self.accepted = None;
    }
}

#[cfg(test)]
mod tests {
    use anima_applications_wire::AdoptedProject;

    use super::*;

    fn list(name: &str) -> AdoptedList {
        AdoptedList {
            complete: true,
            projects: vec![AdoptedProject {
                name: name.to_owned(),
                folder: "/srv/stack".to_owned(),
                files: vec!["/srv/stack/compose.yaml".to_owned()],
            }],
        }
    }

    #[test]
    fn a_list_is_sent_until_accepted_then_on_change_or_hourly() {
        let start = Instant::now();
        let mut report = AdoptedReport::default();
        assert!(report.ask_due(start));
        report.asked(Some(list("wiki")), start);
        assert!(!report.ask_due(start + Duration::from_secs(59)));
        let sent = report.due(start).unwrap();
        report.answered(
            sent.clone(),
            &Answer::<()>::Failed(crate::hub::answer::Cause::Network),
            start,
        );
        assert_eq!(report.due(start).as_ref(), Some(&sent));
        report.answered(sent, &Answer::Accepted(()), start);
        assert_eq!(report.due(start + Duration::from_secs(60)), None);
        assert!(report.due(start + RESEND_EVERY).is_some());
        report.asked(Some(list("blog")), start + Duration::from_secs(60));
        assert_eq!(
            report.due(start + Duration::from_secs(60)),
            Some(list("blog"))
        );
        report.forget();
        report.asked(Some(list("wiki")), start + Duration::from_secs(120));
        assert!(report.due(start + Duration::from_secs(120)).is_some());
    }

    #[test]
    fn a_refused_list_is_left_out_until_it_changes_or_an_hour_passed() {
        let start = Instant::now();
        let mut report = AdoptedReport::default();
        report.asked(Some(list("wiki")), start);
        let sent = report.due(start).unwrap();
        report.answered(sent, &Answer::<()>::Refused(RefusalCode::TooLarge), start);
        assert_eq!(report.due(start + Duration::from_secs(600)), None);
        assert!(report.due(start + RESEND_EVERY).is_some());
        report.asked(Some(list("blog")), start + Duration::from_secs(60));
        assert!(report.due(start + Duration::from_secs(60)).is_some());
    }
}
