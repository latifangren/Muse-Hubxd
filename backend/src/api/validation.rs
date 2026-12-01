use super::ApiError;

pub(super) fn validate_web_url(value: &str) -> Result<(), ApiError> {
    let value = value.trim();
    if value.len() > 2048 {
        return Err(ApiError::BadRequest(
            "URLs must be 2048 characters or fewer",
        ));
    }
    if !value.is_empty()
        && !value.to_ascii_lowercase().starts_with("https://")
        && !value.to_ascii_lowercase().starts_with("http://")
    {
        return Err(ApiError::BadRequest("URLs must use http or https"));
    }
    Ok(())
}
