//! Platform-specific delivery for Mermaid Markdown exports.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Completion {
    Saved,
    Cancelled,
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) async fn save_as(
    markdown: String,
    suggested_name: String,
) -> Result<Completion, String> {
    tokio::task::spawn_blocking(move || {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Export Mermaid Markdown")
            .set_file_name(&suggested_name)
            .add_filter("Markdown", &["md"])
            .save_file()
        else {
            return Ok(Completion::Cancelled);
        };
        let path = markdown_path(&path);
        std::fs::write(&path, markdown.as_bytes()).map_err(|error| {
            format!(
                "The file '{}' could not be written: {error}",
                path.display()
            )
        })?;
        Ok(Completion::Saved)
    })
    .await
    .map_err(|error| format!("The export dialog could not complete: {error}"))?
}

fn markdown_path(path: &Path) -> PathBuf {
    if path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
    {
        path.to_owned()
    } else {
        path.with_extension("md")
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::markdown_path;

    #[test]
    fn native_export_destination_always_uses_markdown_extension() {
        assert_eq!(markdown_path(Path::new("plan")), Path::new("plan.md"));
        assert_eq!(markdown_path(Path::new("plan.MD")), Path::new("plan.MD"));
        assert_eq!(markdown_path(Path::new("plan.txt")), Path::new("plan.md"));
    }
}
