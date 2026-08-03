use std::path::PathBuf;

use tauri::{AppHandle, Manager, Runtime};

pub mod database;
pub mod folder_import;

fn local_page_file_paths(pages: &[database::PageRecord]) -> Vec<PathBuf> {
    pages
        .iter()
        .filter_map(|page| {
            if page.resource.kind == "file" {
                page.resource.path.as_deref().map(PathBuf::from)
            } else {
                None
            }
        })
        .collect()
}

pub fn allow_local_page_assets<R: Runtime>(
    app: &AppHandle<R>,
    snapshot: &database::LibrarySnapshot,
) -> Result<(), String> {
    let scope = app.asset_protocol_scope();

    for path in local_page_file_paths(&snapshot.pages) {
        scope.allow_file(&path).map_err(|error| {
            format!(
                "Failed to allow local page asset {}: {error}",
                path.display()
            )
        })?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::database::{PageRecord, PageResource};
    use super::local_page_file_paths;

    fn page(id: &str, kind: &str, path: Option<&str>) -> PageRecord {
        PageRecord {
            id: id.to_string(),
            chapter_id: "chapter:inkline:001".to_string(),
            index: 0,
            resource: PageResource {
                kind: kind.to_string(),
                path: path.map(str::to_string),
                archive_path: None,
                entry_path: None,
                url: None,
                key: None,
            },
            display_name: id.to_string(),
            width: None,
            height: None,
        }
    }

    #[test]
    fn collects_only_local_file_paths_for_asset_scope() {
        let pages = vec![
            page("local", "file", Some("D:/library/Inkline/001.png")),
            page("missing", "file", None),
            page("remote", "remote", Some("D:/must-not-be-allowed.png")),
            page("generated", "generated", None),
        ];

        assert_eq!(
            local_page_file_paths(&pages),
            vec![PathBuf::from("D:/library/Inkline/001.png")]
        );
    }
}
