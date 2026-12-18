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
    let out = hub.post(auth,r#"mutation($image:String!){scanLibrary(model:"gemma4:26b",kind:"shelf",image:$image){proposalId batchId bounds fields{name value confidence}}}"#,json!({"image":image})).await;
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
    let change = "mutation($input:LibraryRegionInput!){correctLibraryRegion(input:$input)}";
    let input = json!({"input":{"copyId":saved["data"]["saveLibraryBook"]["id"],"ordinal":0,"batchId":rows[0]["batchId"],"bounds":[0,0,333,999],"previous":rows[0]["bounds"]}});
    let corrected = hub.post(auth, change, input.clone()).await;
    assert!(corrected["errors"].is_null(), "{corrected}");
    let stale = hub.post(auth, change, input).await;
    assert!(stale["errors"].is_array());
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

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn library_feed_is_sealed_and_disconnect_clears_the_credential(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    set(&hub, &token, "library", true).await;
    let auth = Some(token.as_str());
    let manage =
        "mutation($input:LibraryConnectionInput!){manageLibraryConnection(input:$input){id code}}";
    let sample = "https://www.goodreads.com/review/list_rss/42?key=private-test&shelf=read";
    let result=hub.post(auth,manage,json!({"input":{"action":"connect","label":"reader","provider":"Goodreads","value":sample}})).await;
    let id = &result["data"]["manageLibraryConnection"]["id"];
    assert!(id.is_string(), "{result}");
    let list = hub
        .post(
            auth,
            "{libraryConnections{id label provider state}}",
            Value::Null,
        )
        .await;
    assert_eq!(
        list["data"]["libraryConnections"][0]["state"], "queued",
        "{list}"
    );
    assert!(!list.to_string().contains("private-test"));
    let count = || {
        sqlx::query_scalar::<_, i64>("select count(*) from credentials.source_secrets")
            .fetch_one(&pool)
    };
    assert_eq!(count().await.unwrap(), 1);
    let out = hub
        .post(
            auth,
            manage,
            json!({"input":{"action":"disconnect","id":id}}),
        )
        .await;
    assert!(out["errors"].is_null(), "{out}");
    assert_eq!(count().await.unwrap(), 0);
}
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn library_film_keeps_multiple_watch_dates(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    set(&hub, &token, "library", true).await;
    let auth = Some(token.as_str());
    let id = Uuid::new_v4();
    for (revision, watched) in [(0, "2025-01-01"), (1, "2026-02-02")] {
        let out=hub.post(auth,"mutation($input:LibraryFilmInput!){saveLibraryFilm(input:$input)}",json!({"input":{"id":id,"revision":revision,"title":"One","format":"digital","released":2020,"watched":watched}})).await;
        assert!(out["errors"].is_null(), "{out}");
    }
    let out = hub
        .post(auth, "{libraryFilms{revision watched}}", Value::Null)
        .await;
    assert_eq!(
        out["data"]["libraryFilms"][0]["watched"],
        json!(["2026-02-02", "2025-01-01"]),
        "{out}"
    );
}
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
#[ignore = "requires local gemma4:26b"]
async fn library_concept_returns_saved_passage(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    set(&hub, &token, "library", true).await;
    let auth = Some(token.as_str());
    let mut input = draft();
    input["notes"] = json!("The sailor steered the ship by the North Star.");
    hub.post(auth, SAVE, json!({"input":input})).await;
    let out = hub
        .post(
            auth,
            r#"{librarySearch(query:"celestial navigation",model:"gemma4:26b"){excerpt score}}"#,
            Value::Null,
        )
        .await;
    assert!(
        out["data"]["librarySearch"][0]["excerpt"]
            .as_str()
            .is_some_and(|s| s.contains("sailor")),
        "{out}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn library_two_print_copies_replay_and_move(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let auth = Some(token.as_str());
    set(&hub, &token, "library", true).await;
    let mut first = draft();
    first["format"] = json!("physical");
    first["isbn"] = json!("0306406152");
    first["status"] = json!("finished");
    first["finished"] = json!("2026-02-02");
    let home = crate::places::add(&hub, &token, crate::places::top("Home")).await;
    let mut books = [first.clone(), first];
    for (i, book) in books.iter_mut().enumerate() {
        let place = crate::places::add(
            &hub,
            &token,
            json!({"name":format!("Shelf {i}"),"parentId":home["id"],"category":"storage","icon":"pin"}),
        )
        .await;
        book["id"] = json!(Uuid::new_v4());
        book["placeId"] = place["id"].clone();
        let query = "mutation($input:LibraryBookInput!,$tracker:LibraryImportInput!){saveLibraryBook(input:$input,tracker:$tracker){revision isbn}}";
        for revision in 0..2 {
            book["revision"] = json!(revision);
            let out=hub.post(auth,query,json!({"input":book,"tracker":{"account":"shelf","provider":"Texts","externalId":i.to_string()}})).await;
            assert_eq!(
                out["data"]["saveLibraryBook"]["isbn"], "9780306406157",
                "{out}"
            );
        }
    }
    let mut moved = books[0].clone();
    moved["revision"] = json!(2);
    moved["placeId"] = books[1]["placeId"].clone();
    let out = hub.post(auth, SAVE, json!({"input":moved})).await;
    assert_eq!(out["data"]["saveLibraryBook"]["revision"], 3, "{out}");
    let counts: (i64, i64, i64) = sqlx::query_as(
        "select count(*),count(distinct edition_id),count(distinct place_id) from library.copy",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(counts, (2, 1, 1));
    let events=hub.post(auth,r#"{timeline(from:"2026-02-01T00:00:00Z",to:"2026-02-03T00:00:00Z",categories:[READING]){edges{node{reference source}}}}"#,Value::Null).await;
    assert_eq!(
        events["data"]["timeline"]["edges"].as_array().map(Vec::len),
        Some(2),
        "{events}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn library_local_profiles_keep_credentials_off_hub(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    set(&hub, &token, "library", true).await;
    let auth = Some(token.as_str());
    let manage =
        "mutation($input:LibraryConnectionInput!){manageLibraryConnection(input:$input){id}}";
    for provider in ["Audible", "Goodreads", "StoryGraph", "Kindle", "Letterboxd"] {
        let out = hub
            .post(
                auth,
                manage,
                json!({"input":{"action":"browser","provider":provider,"label":"home"}}),
            )
            .await;
        let id = &out["data"]["manageLibraryConnection"]["id"];
        assert!(id.is_string(), "{out}");
        let mut row = json!({"external_id":"42","title":"One","author":"Example"});
        if provider == "Letterboxd" {
            row["finished"] = json!("2025-01-02");
            row["released"] = json!(2012);
        }
        let send = |action: &str, rows: Value| {
            hub.post(auth,manage,json!({"input":{"action":action,"provider":provider,"id":id,"value":rows.to_string()}}))
        };
        assert!(send("publish", json!([row, row])).await["errors"].is_array());
        for action in ["publish", "retry", "refresh", "expired", "publish"] {
            let result = send(action, json!([row])).await;
            assert!(result["errors"].is_null(), "{result}");
        }
        let state:(bool,bool,i64)=sqlx::query_as("select secret_id is null,checked is not null and state='ready' and next_run>now()+interval '5 hours',(select count(*) from library.incoming) from library.connection")
            .fetch_one(&pool).await.unwrap();
        assert_eq!(state, (true, true, 1));
        assert!(send("disconnect", Value::Null).await["errors"].is_null());
        assert!(send("publish", json!([row])).await["errors"].is_array());
    }
}
