use super::*;

/// An API key through `createApiKey` with explicitly selected permissions.
fn input_with(name: &str, scope: &str, permissions: &[&str]) -> Value {
    let mut wanted = input(name, scope);
    wanted["permissions"] = json!(permissions);
    wanted
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_335_a_login_token_makes_a_write_key_with_a_permission_and_the_audit_entry_lists_it(
    pool: PgPool,
) {
    let (hub, token) = signed_in(&pool).await;
    let plain = made(&hub, &token, "plain", "WRITE").await;
    let response = create(
        &hub,
        &token,
        input_with("policy", "WRITE", &["DEVICE_POLICY", "DEVICE_LEASE"]),
    )
    .await;
    let key = &response["data"]["createApiKey"]["key"];
    assert_eq!(
        key["permissions"],
        json!(["DEVICE_POLICY", "DEVICE_LEASE"]),
        "{response}"
    );
    assert_eq!(plain["key"]["permissions"], json!([]));

    let listed = hub.post(Some(&token), LIST, json!({})).await;
    let by_name: Vec<_> = listed["data"]["apiKeys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|key| (key["name"].clone(), key["permissions"].clone()))
        .collect();
    assert_eq!(
        by_name,
        [
            (json!("plain"), json!([])),
            (json!("policy"), json!(["DEVICE_POLICY", "DEVICE_LEASE"]))
        ]
    );
    let audited: Vec<Value> = sqlx::query_scalar(
        "select change->'permissions' from events.audit_log \
         where target_type = 'api_key' and action = 'create' order by at, id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        audited,
        [json!([]), json!(["DEVICE_POLICY", "DEVICE_LEASE"])]
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_335_a_read_key_cannot_hold_a_permission_and_a_repeat_is_kept_once(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let response = create(&hub, &token, input_with("read", "READ", &["DEVICE_LEASE"])).await;
    let (code, fields) = coded(&response);
    assert_eq!(code, "VALIDATION", "{response}");
    assert_eq!(fields[0]["field"], "permissions", "{response}");
    assert_eq!(
        count(&pool, "access.api_tokens where kind = 'api_key'").await,
        0
    );

    let twice = ["DEVICE_POLICY", "DEVICE_POLICY"];
    let response = create(&hub, &token, input_with("twice", "WRITE", &twice)).await;
    let key = &response["data"]["createApiKey"]["key"];
    assert_eq!(key["permissions"], json!(["DEVICE_POLICY"]), "{response}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_335_the_database_refuses_a_permission_on_a_read_key(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    made(&hub, &token, "reader", "READ").await;
    let refused = sqlx::query(
        "update access.api_tokens set permissions = array['DEVICE_POLICY'] where name = 'reader'",
    )
    .execute(&pool)
    .await;
    assert!(refused.is_err());
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_335_only_a_login_or_browser_token_grants_a_permission_never_an_api_key(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let secret = secret(&hub, &token, "writer", "WRITE").await;
    let response = create(
        &hub,
        &secret,
        input_with("grabbed", "WRITE", &["DEVICE_LEASE"]),
    )
    .await;
    assert_eq!(coded(&response).0, "FORBIDDEN", "{response}");
    assert_eq!(
        count(&pool, "access.api_tokens where kind = 'api_key'").await,
        1
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_335_a_key_reads_its_own_permissions_and_a_login_token_has_none(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let holder = create(
        &hub,
        &token,
        input_with("holder", "WRITE", &["DEVICE_POLICY"]),
    )
    .await;
    let holder = holder["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    let plain = secret(&hub, &token, "plain", "WRITE").await;
    let ask = |who: String| {
        let hub = &hub;
        async move { hub.post(Some(&who), "{ keyPermissions }", json!({})).await }
    };
    assert_eq!(
        ask(holder).await["data"]["keyPermissions"],
        json!(["DEVICE_POLICY"])
    );
    assert_eq!(ask(plain).await["data"]["keyPermissions"], json!([]));
    assert_eq!(
        ask(token.clone()).await["data"]["keyPermissions"],
        json!([])
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hosting_handoff_grants_are_issued_by_login_and_refused_to_linked_command_line(
    pool: PgPool,
) {
    let (hub, login) = signed_in(&pool).await;
    let linked = hub
        .post(
            Some(&login),
            "mutation { issueCommandLineToken(computer: \"Hosting fixture\") { token } }",
            json!({}),
        )
        .await;
    let linked = linked["data"]["issueCommandLineToken"]["token"]
        .as_str()
        .unwrap_or_else(|| panic!("no linked token: {linked}"));
    for permission in [
        "HOSTING_REQUEST",
        "HOSTING_ROUTE_REQUEST",
        "HOSTING_DOMAIN_REQUEST",
    ] {
        let wanted = input_with(permission, "WRITE", &[permission]);
        let refused = create(&hub, linked, wanted.clone()).await;
        assert_eq!(coded(&refused).0, "FORBIDDEN", "{refused}");
        let created = create(&hub, &login, wanted).await;
        assert_eq!(
            created["data"]["createApiKey"]["key"]["permissions"],
            json!([permission]),
            "{created}"
        );
    }
    assert_eq!(
        count(&pool, "access.api_tokens where kind = 'api_key'").await,
        3
    );
}
