//! HM-T68: `anima billing` with no sign-in of the Anima.ing account (R-845).

use crate::kit::Anima;

#[tokio::test]
async fn hm_t68_with_no_sign_in_of_the_account_billing_says_how_to_sign_in_with_exit_4() {
    let anima = Anima::new();
    let run = anima.run(&["billing"]).await;
    assert_eq!(run.code, 4, "{run:?}");
    assert!(
        run.stderr
            .contains("run anima billing login. A self-hosted hub has no plan."),
        "{}",
        run.stderr
    );
    assert_eq!(run.stdout, "");
    let run = anima.run(&["billing", "--json"]).await;
    assert_eq!(
        (run.code, run.error()["code"].clone()),
        (4, "UNAUTHENTICATED".into())
    );
    let run = anima.run(&["billing", "logout"]).await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stderr
            .contains("was not signed in to an Anima.ing account"),
        "{}",
        run.stderr
    );
}

#[tokio::test]
async fn cloud_reads_use_account_login_and_validate_before_access() {
    let anima = Anima::new();
    let query = anima
        .run(&[
            "cloud",
            "resources",
            "--workload",
            "vpn",
            "--min-cpu",
            "1",
            "--json",
        ])
        .await;
    assert_eq!(query.code, 4, "{query:?}");
    let order = anima
        .run(&["cloud", "status", &"a".repeat(32), "--json"])
        .await;
    assert_eq!(order.code, 4, "{order:?}");
    for args in [
        &["cloud", "resources", "--offer", "west"][..],
        &["cloud", "resources", "--model", "wrong"],
        &["cloud", "status", "../other"],
        &["cloud", "provision"],
    ] {
        let run = anima.run(args).await;
        assert_eq!(run.code, 2, "{run:?}");
    }
}
