use chrono::{TimeDelta, TimeZone as _, Utc};
use uuid::Uuid;

use super::*;
use crate::fleet::access::Scope;
use crate::ids::{DeviceId, JobId, OperatorId, TokenId};

mod authority;
mod enrollment;
mod phones;
mod timing;
mod work;

fn id(value: u128) -> Uuid {
    Uuid::from_u128(value)
}

fn at(minutes: i64) -> chrono::DateTime<Utc> {
    Utc.timestamp_opt(1_800_000_000 + 60 * minutes, 0)
        .single()
        .expect("the fixture time")
}

fn caller(account: u128, token: u128, kind: HolderKind) -> Caller {
    let holder = Holder {
        account: OperatorId::from(id(account)),
        token: TokenId::from(id(token)),
        kind,
        name: Some("Fixture holder".into()),
    };
    Caller::authenticated(holder, Scope::Write, true).expect("an authorized token")
}

fn requested(request_id: u128, platform: Platform) -> Request {
    let (kind, spec) = match platform {
        Platform::Ios => (
            Kind::Simulator,
            Spec::IosSimulator {
                runtime: "ios-26".into(),
                device_type: "fixture-phone".into(),
            },
        ),
        Platform::Android => (
            Kind::Emulator,
            Spec::AndroidEmulator {
                image: "system-images;android-36;default;arm64-v8a".into(),
                device_type: "fixture-emulator".into(),
            },
        ),
    };
    Request {
        request_id: id(request_id),
        platform,
        kind,
        spec,
    }
}

fn claim(account: u128, node: u128, job: u128, attempt: i32) -> Claim {
    Claim {
        worker: Worker {
            account: OperatorId::from(id(account)),
            node: DeviceId::from(id(node)),
        },
        attempt: Attempt {
            job: JobId::from(id(job)),
            attempt,
        },
    }
}

fn active() -> (LeaseBook, Caller, LeaseScope, Claim) {
    let mut book = LeaseBook::default();
    let holder = caller(1, 5, HolderKind::ApiKey);
    let request = book
        .request(&holder, requested(10, Platform::Ios), id(20), at(0))
        .expect("request lease");
    let worker = claim(1, 30, 40, 1);
    book.bind_prepare(request.scope, worker, at(0))
        .expect("grant lease");
    book.prepare_finished(request.scope, worker, PrepareOutcome::Ready, at(0))
        .expect("ready lease");
    (book, holder, request.scope, worker)
}
