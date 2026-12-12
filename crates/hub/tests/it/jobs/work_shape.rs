//! The constraint `jobs_work_shape` (K2 range 0980-0999) holds one row of each work type.
//!
//! Each migration that adds a work type drops `jobs_work_shape` and adds it again whole. Two branches
//! that do so at the same time each lose the clause of the other (SF-501): this test inserts
//! one row of each type, so the train fails when a clause is lost. A new type does not compile here
//! until its row is added (`position`).

use daemon_core::wire::WorkType;
use sqlx::PgPool;
use uuid::Uuid;

/// Each known work type, in the order of [`position`].
const EACH: [WorkType; 22] = [
    WorkType::Build,
    WorkType::Runner,
    WorkType::ContainerAction,
    WorkType::ApplicationApply,
    WorkType::ApplicationBack,
    WorkType::ApplicationRemove,
    WorkType::DockerPrune,
    WorkType::AdoptedApply,
    WorkType::ModelReport,
    WorkType::RuntimeInstall,
    WorkType::ModelPull,
    WorkType::CopyDelete,
    WorkType::CopyAdopt,
    WorkType::ServerStart,
    WorkType::ServerStop,
    WorkType::ModelLoad,
    WorkType::ModelUnload,
    WorkType::ModelMeasure,
    WorkType::ModelKeep,
    WorkType::ModelDrain,
    WorkType::ApplicationAdmission,
    WorkType::CatalogueOverrideApply,
];

/// The place of a type in [`EACH`]. No arm is a wildcard, so a new type stops the build here.
fn position(work_type: WorkType) -> Option<usize> {
    Some(match work_type {
        WorkType::Build => 0,
        WorkType::Runner => 1,
        WorkType::ContainerAction => 2,
        WorkType::ApplicationApply => 3,
        WorkType::ApplicationBack => 4,
        WorkType::ApplicationRemove => 5,
        WorkType::DockerPrune => 6,
        WorkType::AdoptedApply => 7,
        WorkType::ModelReport => 8,
        WorkType::RuntimeInstall => 9,
        WorkType::ModelPull => 10,
        WorkType::CopyDelete => 11,
        WorkType::CopyAdopt => 12,
        WorkType::ServerStart => 13,
        WorkType::ServerStop => 14,
        WorkType::ModelLoad => 15,
        WorkType::ModelUnload => 16,
        WorkType::ModelMeasure => 17,
        WorkType::ModelKeep => 18,
        WorkType::ModelDrain => 19,
        WorkType::ApplicationAdmission => 20,
        WorkType::CatalogueOverrideApply => 21,
        // The follow protocol has no generic job row.
        WorkType::Unknown | WorkType::ContainerFollow => return None,
    })
}

/// The columns of a sound row of one type that `jobs_work_shape` reads.
struct Shape {
    kind: &'static str,
    forge: Option<&'static str>,
    secrets: &'static [&'static str],
    limit_seconds: i64,
    actor: Option<&'static str>,
}

fn shape(work_type: WorkType) -> Shape {
    let host = |secrets, limit_seconds| Shape {
        kind: "host",
        forge: None,
        secrets,
        limit_seconds,
        actor: None,
    };
    match work_type {
        WorkType::Build | WorkType::Runner => Shape {
            kind: "container",
            forge: Some("github"),
            secrets: &[],
            limit_seconds: 3600,
            actor: None,
        },
        WorkType::ContainerAction => host(&[], 120),
        WorkType::ApplicationApply => host(&["compose_file"], 1800),
        WorkType::ApplicationBack | WorkType::ApplicationRemove | WorkType::DockerPrune => {
            host(&[], 600)
        }
        WorkType::AdoptedApply => host(&[], 1800),
        WorkType::ApplicationAdmission => host(&[], 8),
        WorkType::CatalogueOverrideApply => host(&["compose_file", "environment_file"], 1800),
        _ => Shape {
            kind: "model",
            forge: None,
            secrets: &[],
            limit_seconds: 600,
            actor: Some("User"),
        },
    }
}

#[test]
fn k2_each_work_type_has_one_place_in_the_list() {
    for (place, work_type) in EACH.iter().enumerate() {
        assert_eq!(position(*work_type), Some(place), "{work_type:?}");
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn k2_the_work_shape_holds_a_row_of_each_work_type(pool: PgPool) {
    let machine = Uuid::now_v7();
    for work_type in EACH {
        let name = serde_json::to_value(work_type).expect("a type has a name");
        let name = name.as_str().expect("the name is text");
        let shape = shape(work_type);
        let inserted = sqlx::query(
            "insert into jobs.jobs (id, work_type, kind, forge, owner, name, parameters, secrets,
                limit_seconds, limit_idle_seconds, limit_memory_bytes, limit_disk_bytes,
                limit_orphan_seconds, state, created_at, state_changed_at, machine_id, actor)
             values ($1, $2, $3, $4, $5, $6, '{}'::jsonb, $7, $8, 1, 1, 1, 1, 'queued', now(),
                now(), $9, $10)",
        )
        .bind(Uuid::now_v7())
        .bind(name)
        .bind(shape.kind)
        .bind(shape.forge)
        .bind(shape.forge.map(|_| "anima"))
        .bind(shape.forge.map(|_| "anima"))
        .bind(shape.secrets)
        .bind(shape.limit_seconds)
        .bind(shape.forge.is_none().then_some(machine))
        .bind(shape.actor)
        .execute(&pool)
        .await;
        assert!(inserted.is_ok(), "{name}: {inserted:?}");
    }
}
