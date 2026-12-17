use super::{set, signed_in};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
const SAVE: &str = "mutation Save($input:LibraryBookInput!){saveLibraryBook(input:$input){ id revision title written translationYear editionYear notes }}";
const LIST: &str = "{libraryBooks{id revision title written translationYear editionYear notes}}";
fn draft() -> Value {
    json!({"id":Uuid::new_v4(),"revision":0,"workId":Uuid::new_v4(),"editionId":Uuid::new_v4(),
 "translationId":Uuid::new_v4(),"title":"Example","author":"Reader","written":-350,"translationYear":1960,
 "editionYear":2005,"approximate":true,"origin":"","synopsis":"","format":"ebook","spot":"",
 "ownership":"owned","status":"unread","notes":""})
}
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn library_shared_editions_stale_writes_and_off_switch(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let auth = Some(token.as_str());
    assert!(hub.post(auth, LIST, Value::Null).await["errors"].is_array());
    let enabled = set(&hub, &token, "library", true).await;
    assert!(enabled["errors"].is_null(), "{enabled}");
    let mut first = draft();
    let mut second = first.clone();
    second["id"] = json!(Uuid::new_v4());
    let mut other = second.clone();
    other["id"] = json!(Uuid::new_v4());
    other["editionId"] = json!(Uuid::new_v4());
    other["editionYear"] = json!(2018);
    for input in [&first, &second, &other] {
        let out = hub.post(auth, SAVE, json!({"input":input})).await;
        assert_eq!(out["data"]["saveLibraryBook"]["revision"], 1, "{out}");
    }
    let got = hub.post(auth, LIST, Value::Null).await;
    let copies = got["data"]["libraryBooks"].as_array().unwrap();
    assert_eq!(copies.len(), 3);
    assert!(
        copies
            .iter()
            .all(|r| r["written"] == -350 && r["translationYear"] == 1960)
    );
    first["revision"] = json!(1);
    first["notes"] = json!("first copy only");
    let saved = hub.post(auth, SAVE, json!({"input":first})).await;
    assert_eq!(saved["data"]["saveLibraryBook"]["revision"], 2, "{saved}");
    let stale = hub.post(auth, SAVE, json!({"input":first})).await;
    assert_eq!(stale["errors"][0]["extensions"]["code"], "CONFLICT");
    let counts:(i64,i64,i64)=sqlx::query_as("select (select count(*) from library.work),(select count(*) from library.edition),(select count(*) from library.books where notes<>'')").fetch_one(&pool).await.unwrap();
    assert_eq!(counts, (1, 2, 1));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
#[ignore = "requires local Ollama and LIBRARY_TEST_SHELF pointing to a synthetic two-book JPEG"]
async fn library_local_shelf(pool: PgPool) {
    use base64::Engine;
    let (hub, token) = signed_in(&pool).await;
    let auth = Some(token.as_str());
    set(&hub, &token, "library", true).await;
    let image = base64::engine::general_purpose::STANDARD
        .encode(std::fs::read(std::env::var("LIBRARY_TEST_SHELF").unwrap()).unwrap());
    let out = hub.post(auth,r#"mutation($image:String!){scanLibrary(model:"gemma4:26b",kind:"shelf",image:$image){proposalId bounds fields{name value confidence}}}"#,json!({"image":image})).await;
    let rows = out["data"]["scanLibrary"]
        .as_array()
        .unwrap_or_else(|| panic!("{out}"));
    assert_eq!(rows.len(), 2, "{out}");
    assert!(rows[0]["bounds"][0].as_i64() < rows[1]["bounds"][0].as_i64());
    let count =
        || sqlx::query_scalar::<_, i64>("select count(*) from library.copy").fetch_one(&pool);
    assert_eq!(count().await.unwrap(), 0);
    let saved=hub.post(auth,"mutation($input:LibraryBookInput!,$id:String!){saveLibraryBook(input:$input,proposalId:$id){id}}",json!({"input":draft(),"id":rows[0]["proposalId"]})).await;
    assert!(saved["errors"].is_null(), "{saved}");
    let rejected = hub
        .post(
            auth,
            "mutation($id:ID!){rejectExtraction(id:$id){id}}",
            json!({"id":rows[1]["proposalId"]}),
        )
        .await;
    assert!(rejected["errors"].is_null(), "{rejected}");
    assert_eq!(count().await.unwrap(), 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn library_account_replay_keeps_cleared_rating(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let auth = Some(token.as_str());
    set(&hub, &token, "library", true).await;
    let query = "mutation($input:LibraryBookInput!,$tracker:LibraryImportInput!){saveLibraryBook(input:$input,tracker:$tracker){revision rating}}";
    let mut b = draft();
    b["rating"] = json!(4);
    let source = json!({"provider":"Goodreads","account":"first","externalId":"example"});
    for (account, book) in [("first", b.clone()), ("second", draft())] {
        let out=hub.post(auth,query,json!({"input":book,"tracker":{"provider":"Goodreads","account":account,"externalId":"example"}})).await;
        assert_eq!(out["data"]["saveLibraryBook"]["revision"], 1, "{out}");
    }
    b["revision"] = json!(1);
    b["rating"] = Value::Null;
    let out = hub.post(auth, SAVE, json!({"input":b})).await;
    assert_eq!(out["data"]["saveLibraryBook"]["revision"], 2, "{out}");
    b["revision"] = json!(2);
    b["rating"] = json!(5);
    let out = hub
        .post(auth, query, json!({"input":b,"tracker":source}))
        .await;
    assert_eq!(out["data"]["saveLibraryBook"]["revision"], 3, "{out}");
    assert!(out["data"]["saveLibraryBook"]["rating"].is_null());
    let out = hub
        .post(auth, query, json!({"input":draft(),"tracker":source}))
        .await;
    assert_eq!(out["errors"][0]["extensions"]["code"], "CONFLICT", "{out}");
    assert_eq!(
        sqlx::query_scalar::<_, i64>("select count(*) from library.copy")
            .fetch_one(&pool)
            .await
            .unwrap(),
        2
    );
}
