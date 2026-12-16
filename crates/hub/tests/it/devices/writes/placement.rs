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
    sqlx::query("INSERT INTO metrics.daemons (device_id, token_sha256, expires_at) VALUES ($1::text::uuid, $2, now()+interval '1 day')")
            .bind(PVE_01).bind(vec![43_u8;32]).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO devices.map_fixes (device_id,observed_at,latitude,longitude,accuracy,source) VALUES ($1::text::uuid,now(),35,55,100000,'cloud')")
            .bind(PVE_01).execute(&pool).await.unwrap();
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
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(remaining, 0);
        let data = with_variables(
            &first,
            "{deviceMap{automaticLocation pinName category}}",
            json!({}),
        )
        .await
        .data
        .into_json()
        .unwrap();
        assert_eq!(
            data["deviceMap"],
            json!([{"automaticLocation":enabled,"pinName":"Lab","category":"cloud"}])
        );
    }
    let reset = with_variables(&second, write, json!({"id":PVE_01,"p":null})).await;
    assert!(reset.errors.is_empty(), "{:?}", reset.errors);
    let result = with_variables(&first, read, json!({}))
        .await
        .data
        .into_json()
        .unwrap();
    assert_eq!(result["deviceMap"], json!([]));
}
