use super::{Access, HubError, Polled, wait};

fn answer(status: &str) -> Polled {
    Polled {
        status: status.to_owned(),
        interval: 5,
        access: (status == "APPROVED").then(|| Access {
            invite: None,
            claim: "claim".to_owned(),
            hub: "hbuild".to_owned(),
        }),
    }
}

fn lost() -> Result<Polled, HubError> {
    Err(HubError::Unreachable {
        origin: "https://cloud.anima.ing".to_owned(),
        reason: "the account site did not answer".to_owned(),
    })
}

#[tokio::test(start_paused = true)]
async fn hm_t70_a_lost_request_and_a_failing_site_do_not_end_the_wait_for_the_approval() {
    let mut answers = vec![
        Ok(answer("APPROVED")),
        Err(HubError::Malformed { status: 503 }),
        lost(),
        Ok(answer("WAITING")),
    ];
    let access = wait(5, async || answers.pop().unwrap()).await.unwrap();
    assert_eq!(access.claim, "claim");
}

#[tokio::test(start_paused = true)]
async fn hm_t70_the_wait_ends_with_the_code_and_with_an_answer_that_no_retry_changes() {
    let ended = wait(5, async || lost()).await.err().unwrap();
    assert!(ended.to_string().contains("expired"), "{ended}");

    let mut asked = 0;
    let refused = wait(5, async || {
        asked += 1;
        Err(HubError::Malformed { status: 400 })
    })
    .await;
    assert!(refused.is_err());
    assert_eq!(asked, 1);
}
