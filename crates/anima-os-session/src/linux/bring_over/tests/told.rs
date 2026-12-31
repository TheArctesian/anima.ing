//! What a person reads when a request or a job of the bring-over program does not go on.
use super::*;

#[tokio::test]
async fn a_folder_service_that_is_down_is_not_other_work() {
    let error = ask(
        &Fake::refuses("folders_unavailable"),
        "bring-start",
        start(&server(), &json!([{"path":"a"}])),
    )
    .await;
    assert_eq!(
        error.expect_err("refused").to_string(),
        "The folder service does not answer. Try again in a moment."
    );
}

#[tokio::test]
async fn a_failed_job_says_what_the_person_can_do_with_it() {
    for (code, told) in [
        (
            "source_changed",
            "The old copy changed while it was read. Go on to try again.",
        ),
        (
            "not_found",
            "What you chose is not there any more. Choose again.",
        ),
        (
            "folders_unavailable",
            "The folder service does not answer. Try again in a moment.",
        ),
    ] {
        let fake = Fake::done(&json!({"jobs":[{"id":JOB,"error":{"code":code,"message":"x"}}]}));
        let answer = ask(&fake, "bring-status", json!({})).await.expect("jobs");
        let error = json!({"code":code,"message":told});
        assert_eq!(answer["jobs"][0]["error"], error);
    }
    // The same code for a request is about the page, and not about the choice of the job.
    let error = ask(
        &Fake::refuses("not_found"),
        "bring-cancel",
        json!({"job":JOB}),
    )
    .await;
    assert_eq!(
        error.expect_err("refused").to_string(),
        "This is no longer there. Refresh the page."
    );
}

#[tokio::test]
async fn a_job_says_if_it_is_being_cancelled() {
    let fake = Fake::done(&json!({"jobs":[{"id":JOB,"cancelling":true},{"id":JOB}]}));
    let answer = ask(&fake, "bring-status", json!({})).await.expect("jobs");
    assert_eq!(answer["jobs"][0]["cancelling"], true);
    assert_eq!(answer["jobs"][1].get("cancelling"), Some(&Value::Null));
}

#[tokio::test(start_paused = true)]
async fn a_change_that_is_late_may_still_finish_and_a_read_keeps_its_words() {
    let fake = Fake::new("exec sleep 5");
    let job = || json!({"job":JOB});
    let read = "The operation timed out. Check its state before retrying.";
    let late = "This takes longer than expected and may still finish. Look at the list before you try again.";
    for (operation, args, told) in [
        ("bring-status", json!({}), read),
        ("bring-probe", json!({"address":"nas"}), read),
        (
            "bring-start",
            start(&server(), &json!([{"path":"a"}])),
            late,
        ),
        ("bring-approve", job(), late),
        ("bring-cancel", job(), late),
    ] {
        let error = ask(&fake, operation, args).await.expect_err(operation);
        assert_eq!(error.to_string(), told, "{operation}");
    }
}
