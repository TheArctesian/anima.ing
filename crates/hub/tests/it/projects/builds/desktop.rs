//! A desktop build of a project (`queueProjectBuild`, R-809; PRO-031, PRO-034, BLD-041).

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::super::{
    github::{Repo, list},
    kit,
};
use crate::sources::stub::{Reply, Stub};

const QUEUE: &str = "mutation($input:ProjectRecipeBuildInput!) {queueProjectBuild(input:$input)\
    {id state type projectId build{recipe commit target version strategy trigger origin} reason}}";
const LIST: &str =
    "query($project: ID!) {jobs(projectId:$project){nodes{id build{commit target}}}}";

fn compared(stub: &Stub, head: &str, status: &str) {
    stub.reply(
        &format!("/repos/me/app/compare/main...{head}"),
        Reply {
            status: 200,
            headers: Vec::new(),
            body: json!({ "status": status, "ahead_by": 0, "behind_by": 2, "total_commits": 0 })
                .to_string(),
        },
    );
}

fn input(project: &Value, commit: &str, target: &str) -> Value {
    json!({"input":{"request":Uuid::now_v7(),"repository":project["repositories"][0]["id"],
        "recipe":"DESKTOP_RELEASE","commit":commit,"target":target,"version":"0.9.0"}})
}

fn code(reply: &Value) -> &Value {
    &reply["errors"][0]["extensions"]["code"]
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a_commit_of_the_default_branch_of_a_public_repository_is_queued_once(pool: PgPool) {
    let kit = kit(&pool).await;
    let account = kit.connect().await;
    let mut public = Repo::new(1, "me/app");
    public.private = false;
    list(&kit.stub, &[public, Repo::new(2, "me/secret")]);
    kit.run(account).await;
    let app = kit.project("app").await;
    let secret = kit.project("secret").await;
    let (merged, unmerged) = ("ab".repeat(20), "cd".repeat(20));
    compared(&kit.stub, &merged, "behind");
    compared(&kit.stub, &unmerged, "diverged");

    assert_eq!(
        code(
            &kit.post(QUEUE, input(&secret, &merged, "LINUX_X86_64"))
                .await
        ),
        "CONFLICT"
    );
    assert_eq!(
        code(
            &kit.post(QUEUE, input(&app, &unmerged, "LINUX_X86_64"))
                .await
        ),
        "CONFLICT"
    );
    let windows = kit
        .post(QUEUE, input(&app, &merged, "WINDOWS_X86_64"))
        .await;
    assert_eq!(code(&windows), "VALIDATION", "{windows}");
    let mut short = input(&app, &merged, "LINUX_X86_64");
    short["input"]["version"] = json!("0.9");
    assert_eq!(code(&kit.post(QUEUE, short).await), "VALIDATION");

    let submission = input(&app, &merged, "DARWIN_UNIVERSAL");
    let first = kit.post(QUEUE, submission.clone()).await;
    let job = &first["data"]["queueProjectBuild"];
    assert_eq!(job["state"], "QUEUED", "{first}");
    assert_eq!(job["projectId"], app["id"]);
    assert_eq!(
        job["build"],
        json!({"recipe":"desktop_release","commit":merged,"target":"darwin-universal","version":"0.9.0",
            "strategy":null,"trigger":"operator","origin":"default_branch"})
    );
    let replay = kit.post(QUEUE, submission).await;
    assert_eq!(
        &replay["data"]["queueProjectBuild"]["id"], &job["id"],
        "{replay}"
    );
    let twin = kit
        .post(QUEUE, input(&app, &merged, "DARWIN_UNIVERSAL"))
        .await;
    assert_eq!(code(&twin), "CONFLICT", "{twin}");

    let listed = kit.post(LIST, json!({"project": app["id"]})).await;
    let nodes = listed["data"]["jobs"]["nodes"]
        .as_array()
        .unwrap_or_else(|| panic!("{listed}"));
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0]["id"], job["id"]);
    let other = kit.post(LIST, json!({"project": secret["id"]})).await;
    assert_eq!(other["data"]["jobs"]["nodes"], json!([]));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a_project_holds_at_most_four_open_desktop_builds(pool: PgPool) {
    let kit = kit(&pool).await;
    let account = kit.connect().await;
    let mut public = Repo::new(1, "me/app");
    public.private = false;
    list(&kit.stub, &[public]);
    kit.run(account).await;
    let app = kit.project("app").await;
    for (index, target) in ["LINUX_X86_64", "DARWIN_UNIVERSAL"]
        .iter()
        .cycle()
        .take(5)
        .enumerate()
    {
        let commit = format!("{index:040x}");
        compared(&kit.stub, &commit, "identical");
        let reply = kit.post(QUEUE, input(&app, &commit, target)).await;
        if index < 4 {
            assert_eq!(
                reply["data"]["queueProjectBuild"]["state"], "QUEUED",
                "{reply}"
            );
        } else {
            assert_eq!(code(&reply), "CONFLICT", "{reply}");
        }
    }
}
