use crate::core::error::AppResult;
use crate::core::types::Transcript;

/// The transcript as pretty camelCase JSON; export options do not apply.
pub(super) fn render(t: &Transcript) -> AppResult<Vec<u8>> {
    Ok(serde_json::to_vec_pretty(t)?)
}
