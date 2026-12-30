use super::*;
use crate::fleet::devices::store;

fn names(devices: &[Device]) -> Vec<&str> {
    devices.iter().map(|device| device.name.as_str()).collect()
}

async fn list(
    pool: &sqlx::PgPool,
    filter: &DeviceFilter,
    first: usize,
    after: Option<&str>,
) -> Result<(Vec<Device>, bool, i64), Error> {
    let page = store::list(pool, filter, first, after).await?;
    Ok((page.devices, page.has_next_page, page.total))
}

fn filter() -> DeviceFilter {
    DeviceFilter::default()
}

store_test! {
    async fn api_006_a_mixed_case_name_sorts_first_and_agrees_with_page_after(pool: PgPool) {
        let mut conn = pool.acquire().await.unwrap();
        let device = NewDevice { name: "Zeta-box".into(), ..super::record("Zeta-box") };
        let id = device_id("0190a000-0000-7000-8002-0000000000f1");
        store::create_device(&mut conn, id, instant("2026-11-02T10:00:00Z"), &device).await.unwrap();
        let (all, ..) = list(&pool, &filter(), 200, None).await.unwrap();
        assert_eq!(all[0].name, "Zeta-box");
        let expected: Vec<_> = page_after(&all, |d| d.name.as_str(), Some("Zeta-box"), 3)
            .rows.into_iter().cloned().collect();
        let (page, ..) = list(&pool, &filter(), 3, Some("Zeta-box")).await.unwrap();
        assert_eq!(page, expected);
        assert_eq!(names(&page), ["backup-02", "docker-host", "home-assistant"]);
    }

    async fn api_006_total_counts_the_filtered_set_ignoring_the_cursor(pool: PgPool) {
        let by_site = DeviceFilter { site: Some(site_id(OFFICE_2)), ..filter() };
        let (page, has_next, total) = list(&pool, &by_site, 1, Some("linux-pc-office-2")).await.unwrap();
        assert_eq!((names(&page), has_next, total), (vec!["mac-office-2"], true, 3));
    }

    async fn dev_003_percent_underscore_and_backslash_in_the_name_filter_match_literally(pool: PgPool) {
        let mut conn = pool.acquire().await.unwrap();
        let device = NewDevice { name: "100%_disk\\x".into(), ..super::record("p") };
        let id = device_id("0190a000-0000-7000-8002-0000000000f1");
        store::create_device(&mut conn, id, instant("2026-11-02T10:00:00Z"), &device).await.unwrap();
        for (input, expected) in [("%", 1), ("_", 1), ("\\", 1), ("0%_d", 1), ("0_%d", 0), ("xyz", 0)] {
            let by_name = DeviceFilter { name: Some(input.into()), ..filter() };
            let (_, _, total) = list(&pool, &by_name, 5, None).await.unwrap();
            assert_eq!(total, expected, "{input:?}");
        }
    }

    async fn vpn_002_devices_by_sites_returns_only_those_sites_in_name_order(pool: PgPool) {
        let found = store::devices_by_sites(&pool, &[site_id(OFFICE_1), site_id(OFFICE_2)]).await.unwrap();
        assert_eq!(names(&found), ["linux-pc-office-2", "mac-office-1", "mac-office-2", "win-desktop"]);
        assert_eq!(store::devices_by_sites(&pool, &[]).await.unwrap().len(), 0);
    }
}
