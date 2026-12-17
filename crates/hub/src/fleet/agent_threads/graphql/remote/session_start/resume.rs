use super::{ErrorCode, ID, Program, Result, Uuid, coded, field, internal, remote, sessions};

/// The session that `continues` names: an imported reference of this node and program.
pub(super) async fn resume(
    db: &sqlx::PgPool,
    continues: Option<&ID>,
    (device, program): (Uuid, Program),
    local_model: Option<&str>,
) -> Result<Option<remote::Resume>> {
    let Some(reference) = continues else {
        return Ok(None);
    };
    let not_found = || coded("No session reference has this ID.", ErrorCode::NotFound);
    let reference: Uuid = reference.parse().map_err(|_| not_found())?;
    let imported = sessions::imported(db, reference)
        .await
        .map_err(internal)?
        .ok_or_else(|| field("continues", "Import the session before you continue it."))?;
    let word = match program {
        Program::ClaudeCode => "claude_code",
        Program::Codex => "codex",
    };
    if Uuid::from(imported.device) != device || imported.program != word {
        return Err(field(
            "continues",
            "The session is on a different node or of a different program.",
        ));
    }
    if imported.local_model.as_deref() != local_model {
        return Err(field(
            "localModel",
            "Use the same model to continue this session.",
        ));
    }
    Ok(Some(remote::Resume {
        reference,
        session: imported.session,
    }))
}
