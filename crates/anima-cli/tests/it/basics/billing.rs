//! HM-T68: `anima billing` with no sign-in of the Anima.ing account (R-NEW-hubbilling).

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
