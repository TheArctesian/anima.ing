use super::{super::status::bounded_text, Finding, UnitState, docker, unit};

const REFERENCE: &str = "/etc/anima/workspace-image";
const VERIFIED: &str = "/var/lib/anima-workspace-image/verified";

#[derive(Debug, PartialEq)]
enum Image {
    Verified,
    Different,
    Missing,
    Unknown,
}

pub async fn check() -> Finding {
    let (loading, image) = tokio::join!(unit("anima-workspace-image.service"), image());
    judge(loading, &image)
}

async fn image() -> Image {
    let Some(reference) = bounded_text(REFERENCE, 512).filter(|name| !name.is_empty()) else {
        return Image::Unknown;
    };
    let inspect = ["image", "inspect", "--format", "{{.Id}}", &reference];
    if let Ok(identity) = docker::ask(&inspect).await {
        return compare(&identity, bounded_text(VERIFIED, 512).as_deref());
    }
    // An absent image and an engine that is down both fail above; only the list tells them apart.
    match docker::ask(&["image", "ls", "--quiet", &reference]).await {
        Ok(found) if found.trim().is_empty() => Image::Missing,
        _ => Image::Unknown,
    }
}

fn compare(identity: &str, verified: Option<&str>) -> Image {
    match verified {
        Some(verified) if verified == identity.trim() => Image::Verified,
        Some(_) => Image::Different,
        None => Image::Unknown,
    }
}

fn judge(loading: UnitState, image: &Image) -> Finding {
    match (loading, image) {
        (UnitState::Activating, _) => Finding::unchecked(
            "The workspace image is still loading, which can take some minutes after an update. Check again later.",
        ),
        (UnitState::Failed, _) => Finding::problem(
            "The workspace image did not load, so agents cannot start. Correct any Docker or Disk problem here, then restart this computer.",
        ),
        (_, Image::Missing) => Finding::problem(
            "The workspace image is missing, so agents cannot start. Restart this computer to load it again.",
        ),
        (_, Image::Different) => Finding::problem(
            "The workspace image is not the one that this computer tested. Restart this computer to test it again.",
        ),
        (UnitState::Active, Image::Verified) => {
            Finding::ok("The workspace image is loaded and passed its start test.")
        }
        _ => Finding::unchecked("The workspace image could not be read. Look at Docker first."),
    }
}

#[cfg(test)]
mod tests {
    use super::{super::State, Image, UnitState, compare, judge};

    #[test]
    fn only_a_loaded_and_verified_image_is_ok() {
        for (loading, image, state) in [
            (UnitState::Active, Image::Verified, State::Ok),
            (UnitState::Active, Image::Missing, State::Problem),
            (UnitState::Active, Image::Different, State::Problem),
            (UnitState::Failed, Image::Unknown, State::Problem),
            (UnitState::Activating, Image::Missing, State::CouldNotCheck),
            (UnitState::Active, Image::Unknown, State::CouldNotCheck),
            (UnitState::Unknown, Image::Verified, State::CouldNotCheck),
        ] {
            assert_eq!(judge(loading, &image).state, state, "{loading:?} {image:?}");
        }
    }

    #[test]
    fn an_image_counts_as_verified_only_against_the_record_of_its_test() {
        assert_eq!(compare("sha256:aa\n", Some("sha256:aa")), Image::Verified);
        assert_eq!(compare("sha256:aa\n", Some("sha256:bb")), Image::Different);
        assert_eq!(compare("sha256:aa\n", None), Image::Unknown);
    }
}
