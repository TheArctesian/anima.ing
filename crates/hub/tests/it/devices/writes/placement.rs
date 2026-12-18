use super::{PVE_01, PgPool, error_json, json, schema_for, validation_fields, with_variables};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn device_map_shared_placement(pool: PgPool) {
    let write =
        "mutation($id:ID!,$p:DevicePlacementInput){setDevicePlacement(deviceId:$id,input:$p)}";
    let read = "{deviceMap{pinName pinLatitude pinLongitude category}}";
    let first = schema_for(&pool);
    let second = schema_for(&pool);
    let pin = json!({"pinName":"Lab","pinLatitude":35.5,"pinLongitude":-117.0,"category":"cloud"});
    let saved = with_variables(&first, write, json!({"id":PVE_01,"p":pin})).await;
    assert!(saved.errors.is_empty(), "{:?}", saved.errors);
    for bad in [json!({"category":"other"}), json!({"pinLatitude":42})] {
        let failed = with_variables(&first, write, json!({"id":PVE_01,"p":bad})).await;
        assert_eq!(validation_fields(&error_json(&failed)), ["input"]);
    }
    let result = with_variables(&second, read, json!({}))
        .await
        .data
        .into_json()
        .unwrap();
    assert_eq!(result["deviceMap"], json!([pin]));
    enrolled_fix(&pool, PVE_01, 0, 43).await;
    check_sharing(&pool, write).await;
    let reset = with_variables(&second, write, json!({"id":PVE_01,"p":null})).await;
    assert!(reset.errors.is_empty(), "{:?}", reset.errors);
    let result = with_variables(&first, read, json!({}))
        .await
        .data
        .into_json()
        .unwrap();
    assert_eq!(
        result["deviceMap"],
        json!([{"pinName":null,"pinLatitude":null,"pinLongitude":null,"category":null}])
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn clear_pins_requires_every_automatic_position_to_be_fresh(pool: PgPool) {
    let second = "0190a000-0000-7000-8002-000000000002";
    let schema = schema_for(&pool);
    for (id, age, token) in [(PVE_01, 0, 1_u8), (second, 5, 2_u8)] {
        enrolled_fix(&pool, id, age, token).await;
        let pin = json!({"pinName":"Lab","pinLatitude":10,"pinLongitude":20,"category":if age == 0 {Some("server")} else {None}});
        let saved = with_variables(
            &schema,
            "mutation($id:ID!,$p:DevicePlacementInput){setDevicePlacement(deviceId:$id,input:$p)}",
            json!({"id":id,"p":pin}),
        )
        .await;
        assert!(saved.errors.is_empty(), "{:?}", saved.errors);
    }
    let clear = "mutation($ids:[ID!]!){clearDevicePins(deviceIds:$ids)}";
    let ids = json!({"ids":[second,PVE_01,PVE_01]});
    let refused = with_variables(&schema, clear, ids.clone()).await;
    assert_eq!(validation_fields(&error_json(&refused)), ["deviceIds"]);
    let read = "{deviceMap{pinName category locationStatus latitude}}";
    let before = with_variables(&schema, read, json!({}))
        .await
        .data
        .into_json()
        .unwrap();
    assert_eq!(
        before["deviceMap"],
        json!([
            {"pinName":"Lab","category":"server","locationStatus":"current","latitude":35.0},
            {"pinName":"Lab","category":null,"locationStatus":"last-known","latitude":35.0}
        ])
    );
    sqlx::query("UPDATE devices.map_fixes SET observed_at=$1")
        .bind(super::now())
        .execute(&pool)
        .await
        .unwrap();
    let cleared = with_variables(&schema, clear, ids).await;
    assert!(cleared.errors.is_empty(), "{:?}", cleared.errors);
    let after = with_variables(&schema, read, json!({}))
        .await
        .data
        .into_json()
        .unwrap();
    assert_eq!(
        after["deviceMap"],
        json!([
            {"pinName":null,"category":"server","locationStatus":"current","latitude":35.0},
            {"pinName":null,"category":null,"locationStatus":"current","latitude":35.0}
        ])
    );
}

async fn enrolled_fix(pool: &PgPool, id: &str, age: i64, token: u8) {
    sqlx::query(
        "INSERT INTO metrics.daemons (device_id,token_sha256,expires_at)
            VALUES ($1::text::uuid,$2,now()+interval '1 day')",
    )
    .bind(id)
    .bind(vec![token; 32])
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO devices.map_fixes (device_id,observed_at,latitude,longitude,accuracy,source)
            VALUES ($1::text::uuid,$2,35,55,10,'gps')",
    )
    .bind(id)
    .bind(super::now() - chrono::TimeDelta::minutes(age))
    .execute(pool)
    .await
    .unwrap();
}

async fn check_sharing(pool: &PgPool, write: &str) {
    let first = schema_for(pool);
    let second = schema_for(pool);
    let shared = with_variables(
        &first,
        write,
        json!({"id":PVE_01,"p":{"shareLocation":true}}),
    )
    .await;
    assert!(shared.errors.is_empty(), "{:?}", shared.errors);
    let before = with_variables(&first, "{deviceMap{shareLocation pinName}}", json!({})).await;
    assert_eq!(
        before.data.into_json().unwrap()["deviceMap"][0],
        json!({"shareLocation":true,"pinName":"Lab"})
    );
    for enabled in [false, true] {
        let result = with_variables(
            &second,
            write,
            json!({"id":PVE_01,"p":{"automaticLocation":enabled}}),
        )
        .await;
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        let remaining: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM devices.map_fixes WHERE device_id=$1::text::uuid",
        )
        .bind(PVE_01)
        .fetch_one(pool)
        .await
        .unwrap();
        assert_eq!(remaining, 0);
        let data = with_variables(
            &first,
            "{deviceMap{automaticLocation shareLocation pinName category}}",
            json!({}),
        )
        .await
        .data
        .into_json()
        .unwrap();
        assert_eq!(
            data["deviceMap"],
            json!([{"automaticLocation":enabled,"shareLocation":false,"pinName":"Lab","category":"cloud"}])
        );
    }
}
