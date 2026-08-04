use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

const DATABASE_FILE_NAME: &str = "library.sqlite3";
const SCHEMA_VERSION: i64 = 2;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseInfo {
    pub path: String,
    pub schema_version: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceRef {
    pub id: String,
    pub kind: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SeriesRecord {
    pub id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub status: String,
    pub source: SourceRef,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BookRecord {
    pub id: String,
    pub series_id: String,
    pub title: String,
    pub index: i64,
    pub source: SourceRef,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseRecord {
    pub id: String,
    pub book_id: String,
    pub title: String,
    pub source: SourceRef,
    pub preferred: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AssetRecord {
    pub id: String,
    pub release_id: String,
    pub source: SourceRef,
    pub kind: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContentIdentityRecord {
    pub series: SeriesRecord,
    pub books: Vec<BookRecord>,
    pub releases: Vec<ReleaseRecord>,
    pub assets: Vec<AssetRecord>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MangaRecord {
    pub id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub status: String,
    pub source: SourceRef,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChapterRecord {
    pub id: String,
    pub manga_id: String,
    pub title: String,
    pub index: i64,
    pub source: SourceRef,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageResource {
    pub kind: String,
    pub path: Option<String>,
    pub archive_path: Option<String>,
    pub entry_path: Option<String>,
    pub url: Option<String>,
    pub key: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageRecord {
    pub id: String,
    pub chapter_id: String,
    pub index: i64,
    pub resource: PageResource,
    pub display_name: String,
    pub width: Option<i64>,
    pub height: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryItemRecord {
    pub id: String,
    pub manga_id: String,
    pub title: String,
    pub favorite: bool,
    pub tags: Vec<String>,
    pub rating: Option<f64>,
    pub last_read_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub source: SourceRef,
    pub manga: MangaRecord,
    pub chapters: Vec<ChapterRecord>,
    pub pages: Vec<PageRecord>,
    pub library_item: LibraryItemRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<ContentIdentityRecord>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReadingProgressRecord {
    pub chapter_id: String,
    pub page_id: Option<String>,
    pub page_index: i64,
    pub page_count: i64,
    pub completed: bool,
    pub updated_at: String,
}

#[tauri::command]
pub fn storage_init_database<R: Runtime>(app: AppHandle<R>) -> Result<DatabaseInfo, String> {
    let path = database_path(&app)?;
    initialize_database(&path)
}

#[tauri::command]
pub fn storage_upsert_library_snapshot<R: Runtime>(
    app: AppHandle<R>,
    mut snapshot: LibrarySnapshot,
) -> Result<LibrarySnapshot, String> {
    let path = database_path(&app)?;
    let mut connection = open_database(&path)?;
    snapshot.identity = Some(content_identity_from_snapshot(&snapshot));
    upsert_library_snapshot(&mut connection, &snapshot)?;
    super::allow_local_page_assets(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
pub fn storage_get_library_snapshot<R: Runtime>(
    app: AppHandle<R>,
    manga_id: String,
) -> Result<Option<LibrarySnapshot>, String> {
    let path = database_path(&app)?;
    let connection = open_database(&path)?;
    let snapshot = get_library_snapshot(&connection, &manga_id)?;

    if let Some(snapshot) = &snapshot {
        super::allow_local_page_assets(&app, snapshot)?;
    }

    Ok(snapshot)
}

#[tauri::command]
pub fn storage_list_library_items<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Vec<LibraryItemRecord>, String> {
    let path = database_path(&app)?;
    let connection = open_database(&path)?;
    list_library_items(&connection)
}

#[tauri::command]
pub fn storage_upsert_reading_progress<R: Runtime>(
    app: AppHandle<R>,
    progress: ReadingProgressRecord,
) -> Result<ReadingProgressRecord, String> {
    let path = database_path(&app)?;
    let mut connection = open_database(&path)?;
    upsert_reading_progress(&mut connection, &progress)?;
    Ok(progress)
}

#[tauri::command]
pub fn storage_get_reading_progress<R: Runtime>(
    app: AppHandle<R>,
    chapter_id: String,
) -> Result<Option<ReadingProgressRecord>, String> {
    let path = database_path(&app)?;
    let connection = open_database(&path)?;
    get_reading_progress(&connection, &chapter_id)
}

pub fn initialize_database(path: &Path) -> Result<DatabaseInfo, String> {
    let connection = open_connection(path)?;
    ensure_schema(&connection)?;

    Ok(DatabaseInfo {
        path: path.to_string_lossy().into_owned(),
        schema_version: SCHEMA_VERSION,
    })
}

fn database_path<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|path| path.join(DATABASE_FILE_NAME))
        .map_err(|error| format!("Failed to resolve app config directory: {error}"))
}

pub(super) fn open_database(path: &Path) -> Result<Connection, String> {
    let connection = open_connection(path)?;
    ensure_schema(&connection)?;

    Ok(connection)
}

fn open_connection(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Failed to create database directory: {error}"))?;
    }

    let connection =
        Connection::open(path).map_err(|error| format!("Failed to open database: {error}"))?;
    connection
        .execute_batch(
            "
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            ",
        )
        .map_err(|error| format!("Failed to configure database: {error}"))?;

    Ok(connection)
}

fn ensure_schema(connection: &Connection) -> Result<(), String> {
    let mut schema_version = current_schema_version(connection)?;

    if schema_version == 0 {
        apply_schema_v1(connection)?;
        schema_version = 1;
    }

    if schema_version == 1 {
        apply_schema_v2(connection)?;
        schema_version = 2;
    }

    if schema_version != SCHEMA_VERSION {
        return Err(format!(
            "Unsupported database schema version: {schema_version}"
        ));
    }

    Ok(())
}

fn current_schema_version(connection: &Connection) -> Result<i64, String> {
    connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|error| format!("Failed to read schema version: {error}"))
}

fn apply_schema_v1(connection: &Connection) -> Result<(), String> {
    connection
        .execute_batch(
            "
            CREATE TABLE source (
                id TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                name TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE manga (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                authors_json TEXT NOT NULL,
                status TEXT NOT NULL,
                source_id TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
            );

            CREATE TABLE chapter (
                id TEXT PRIMARY KEY,
                manga_id TEXT NOT NULL,
                title TEXT NOT NULL,
                chapter_index INTEGER NOT NULL,
                source_id TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (manga_id) REFERENCES manga(id) ON DELETE CASCADE,
                FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
            );

            CREATE TABLE page (
                id TEXT PRIMARY KEY,
                chapter_id TEXT NOT NULL,
                page_index INTEGER NOT NULL,
                resource_json TEXT NOT NULL,
                display_name TEXT NOT NULL,
                width INTEGER,
                height INTEGER,
                FOREIGN KEY (chapter_id) REFERENCES chapter(id) ON DELETE CASCADE
            );

            CREATE TABLE library_item (
                id TEXT PRIMARY KEY,
                manga_id TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                favorite INTEGER NOT NULL CHECK (favorite IN (0, 1)),
                tags_json TEXT NOT NULL,
                rating REAL CHECK (rating IS NULL OR (rating >= 0 AND rating <= 5)),
                last_read_at TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (manga_id) REFERENCES manga(id) ON DELETE CASCADE
            );

            CREATE TABLE reading_progress (
                chapter_id TEXT PRIMARY KEY,
                page_id TEXT,
                page_index INTEGER NOT NULL,
                page_count INTEGER NOT NULL,
                completed INTEGER NOT NULL CHECK (completed IN (0, 1)),
                updated_at TEXT NOT NULL,
                FOREIGN KEY (chapter_id) REFERENCES chapter(id) ON DELETE CASCADE,
                FOREIGN KEY (page_id) REFERENCES page(id) ON DELETE SET NULL
            );

            CREATE INDEX idx_manga_source_id ON manga(source_id);
            CREATE INDEX idx_chapter_manga_order ON chapter(manga_id, chapter_index);
            CREATE INDEX idx_page_chapter_order ON page(chapter_id, page_index);
            CREATE INDEX idx_library_item_updated_at ON library_item(updated_at);
            PRAGMA user_version = 1;
            ",
        )
        .map_err(|error| format!("Failed to initialize database schema: {error}"))
}

fn apply_schema_v2(connection: &Connection) -> Result<(), String> {
    let transaction = connection
        .unchecked_transaction()
        .map_err(|error| format!("Failed to start schema v2 migration: {error}"))?;

    transaction
        .execute_batch(
            "
            CREATE TABLE series (
                id TEXT PRIMARY KEY,
                legacy_manga_id TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                authors_json TEXT NOT NULL,
                status TEXT NOT NULL,
                source_id TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (legacy_manga_id) REFERENCES manga(id) ON DELETE CASCADE,
                FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
            );

            CREATE TABLE book (
                id TEXT PRIMARY KEY,
                series_id TEXT NOT NULL,
                legacy_chapter_id TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                book_index INTEGER NOT NULL,
                source_id TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (series_id) REFERENCES series(id) ON DELETE CASCADE,
                FOREIGN KEY (legacy_chapter_id) REFERENCES chapter(id) ON DELETE CASCADE,
                FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
            );

            CREATE TABLE \"release\" (
                id TEXT PRIMARY KEY,
                book_id TEXT NOT NULL,
                title TEXT NOT NULL,
                source_id TEXT NOT NULL,
                is_preferred INTEGER NOT NULL CHECK (is_preferred IN (0, 1)),
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (book_id) REFERENCES book(id) ON DELETE CASCADE,
                FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
            );

            CREATE TABLE asset (
                id TEXT PRIMARY KEY,
                release_id TEXT NOT NULL,
                source_id TEXT NOT NULL,
                kind TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (release_id) REFERENCES \"release\"(id) ON DELETE CASCADE,
                FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
            );

            ALTER TABLE page ADD COLUMN asset_id TEXT REFERENCES asset(id) ON DELETE CASCADE;
            ALTER TABLE library_item ADD COLUMN series_id TEXT REFERENCES series(id) ON DELETE CASCADE;
            ALTER TABLE reading_progress ADD COLUMN release_id TEXT REFERENCES \"release\"(id) ON DELETE CASCADE;

            INSERT INTO series (
                id, legacy_manga_id, title, authors_json, status, source_id, created_at, updated_at
            )
            SELECT
                CASE
                    WHEN manga.id LIKE 'manga:%' THEN 'series:' || substr(manga.id, 7)
                    ELSE 'series:legacy:' || manga.id
                END,
                manga.id,
                manga.title,
                manga.authors_json,
                manga.status,
                manga.source_id,
                manga.created_at,
                manga.updated_at
            FROM manga;

            INSERT INTO book (
                id, series_id, legacy_chapter_id, title, book_index, source_id, created_at, updated_at
            )
            SELECT
                CASE
                    WHEN chapter.id LIKE 'chapter:%' THEN 'book:' || substr(chapter.id, 9)
                    ELSE 'book:legacy:' || chapter.id
                END,
                series.id,
                chapter.id,
                chapter.title,
                chapter.chapter_index,
                chapter.source_id,
                chapter.created_at,
                chapter.updated_at
            FROM chapter
            INNER JOIN series ON series.legacy_manga_id = chapter.manga_id;

            INSERT INTO \"release\" (
                id, book_id, title, source_id, is_preferred, created_at, updated_at
            )
            SELECT
                CASE
                    WHEN chapter.id LIKE 'chapter:%' THEN 'release:' || substr(chapter.id, 9) || ':default'
                    ELSE 'release:legacy:' || chapter.id || ':default'
                END,
                book.id,
                chapter.title,
                chapter.source_id,
                1,
                chapter.created_at,
                chapter.updated_at
            FROM chapter
            INNER JOIN book ON book.legacy_chapter_id = chapter.id;

            INSERT INTO asset (
                id, release_id, source_id, kind, created_at, updated_at
            )
            SELECT
                CASE
                    WHEN chapter.id LIKE 'chapter:%' THEN 'asset:' || substr(chapter.id, 9) || ':default'
                    ELSE 'asset:legacy:' || chapter.id || ':default'
                END,
                \"release\".id,
                chapter.source_id,
                CASE source.kind
                    WHEN 'local-folder' THEN 'folder'
                    WHEN 'local-archive' THEN 'archive'
                    WHEN 'generated' THEN 'generated'
                    ELSE 'remote'
                END,
                chapter.created_at,
                chapter.updated_at
            FROM chapter
            INNER JOIN book ON book.legacy_chapter_id = chapter.id
            INNER JOIN \"release\" ON \"release\".book_id = book.id
            INNER JOIN source ON source.id = chapter.source_id;

            UPDATE page
            SET asset_id = (
                SELECT asset.id
                FROM book
                INNER JOIN \"release\" ON \"release\".book_id = book.id
                INNER JOIN asset ON asset.release_id = \"release\".id
                WHERE book.legacy_chapter_id = page.chapter_id
            );

            UPDATE library_item
            SET series_id = (
                SELECT series.id
                FROM series
                WHERE series.legacy_manga_id = library_item.manga_id
            );

            UPDATE reading_progress
            SET release_id = (
                SELECT \"release\".id
                FROM book
                INNER JOIN \"release\" ON \"release\".book_id = book.id
                WHERE book.legacy_chapter_id = reading_progress.chapter_id
            );

            CREATE INDEX idx_series_source_id ON series(source_id);
            CREATE INDEX idx_book_series_order ON book(series_id, book_index);
            CREATE INDEX idx_release_book_id ON \"release\"(book_id);
            CREATE INDEX idx_asset_release_id ON asset(release_id);
            CREATE INDEX idx_page_asset_order ON page(asset_id, page_index);
            CREATE INDEX idx_library_item_series_id ON library_item(series_id);
            CREATE INDEX idx_reading_progress_release_id ON reading_progress(release_id);
            ",
        )
        .map_err(|error| format!("Failed to apply schema v2 migration: {error}"))?;

    validate_v2_migration(&transaction)?;
    transaction
        .pragma_update(None, "user_version", SCHEMA_VERSION)
        .map_err(|error| format!("Failed to record schema v2 migration: {error}"))?;
    transaction
        .commit()
        .map_err(|error| format!("Failed to commit schema v2 migration: {error}"))
}

fn validate_v2_migration(connection: &Connection) -> Result<(), String> {
    for (legacy_table, target_table) in [
        ("manga", "series"),
        ("chapter", "book"),
        ("chapter", "release"),
        ("chapter", "asset"),
    ] {
        let legacy_count = row_count(connection, legacy_table)?;
        let target_count = row_count(connection, target_table)?;

        if legacy_count != target_count {
            return Err(format!(
                "Failed to validate schema v2 migration: {legacy_table} has {legacy_count} rows but {target_table} has {target_count}"
            ));
        }
    }

    for (table, column) in [
        ("page", "asset_id"),
        ("library_item", "series_id"),
        ("reading_progress", "release_id"),
    ] {
        let missing_count: i64 = connection
            .query_row(
                &format!("SELECT COUNT(*) FROM \"{table}\" WHERE \"{column}\" IS NULL"),
                [],
                |row| row.get(0),
            )
            .map_err(|error| format!("Failed to validate schema v2 {table}.{column}: {error}"))?;

        if missing_count != 0 {
            return Err(format!(
                "Failed to validate schema v2 migration: {table}.{column} has {missing_count} missing references"
            ));
        }
    }

    Ok(())
}

fn row_count(connection: &Connection, table: &str) -> Result<i64, String> {
    connection
        .query_row(&format!("SELECT COUNT(*) FROM \"{table}\""), [], |row| {
            row.get(0)
        })
        .map_err(|error| format!("Failed to count {table} rows: {error}"))
}

pub(super) fn upsert_library_snapshot(
    connection: &mut Connection,
    snapshot: &LibrarySnapshot,
) -> Result<(), String> {
    let transaction = connection
        .transaction()
        .map_err(|error| format!("Failed to start database transaction: {error}"))?;

    upsert_source(&transaction, &snapshot.source)?;
    upsert_source(&transaction, &snapshot.manga.source)?;
    upsert_manga(&transaction, &snapshot.manga)?;
    upsert_series_from_manga(&transaction, &snapshot.manga)?;
    for chapter in &snapshot.chapters {
        upsert_source(&transaction, &chapter.source)?;
        upsert_chapter(&transaction, chapter)?;
        upsert_book_hierarchy_from_chapter(&transaction, chapter)?;
    }
    for page in &snapshot.pages {
        upsert_page(&transaction, page)?;
    }
    upsert_library_item(&transaction, &snapshot.library_item)?;

    transaction
        .commit()
        .map_err(|error| format!("Failed to commit library snapshot: {error}"))
}

fn upsert_source(connection: &Connection, source: &SourceRef) -> Result<(), String> {
    connection
        .execute(
            "
            INSERT INTO source (id, kind, name)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(id) DO UPDATE SET
                kind = excluded.kind,
                name = excluded.name,
                updated_at = CURRENT_TIMESTAMP
            ",
            params![source.id, source.kind, source.name],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert source: {error}"))
}

fn upsert_manga(connection: &Connection, manga: &MangaRecord) -> Result<(), String> {
    let authors_json = serialize_json(&manga.authors)?;
    connection
        .execute(
            "
            INSERT INTO manga (id, title, authors_json, status, source_id, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                authors_json = excluded.authors_json,
                status = excluded.status,
                source_id = excluded.source_id,
                updated_at = excluded.updated_at
            ",
            params![
                manga.id,
                manga.title,
                authors_json,
                manga.status,
                manga.source.id,
                manga.created_at,
                manga.updated_at
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert manga: {error}"))
}

fn upsert_series_from_manga(connection: &Connection, manga: &MangaRecord) -> Result<(), String> {
    let authors_json = serialize_json(&manga.authors)?;
    connection
        .execute(
            "
            INSERT INTO series (
                id, legacy_manga_id, title, authors_json, status, source_id, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            ON CONFLICT(id) DO UPDATE SET
                legacy_manga_id = excluded.legacy_manga_id,
                title = excluded.title,
                authors_json = excluded.authors_json,
                status = excluded.status,
                source_id = excluded.source_id,
                updated_at = excluded.updated_at
            ",
            params![
                series_id_from_manga_id(&manga.id),
                manga.id,
                manga.title,
                authors_json,
                manga.status,
                manga.source.id,
                manga.created_at,
                manga.updated_at,
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert series compatibility record: {error}"))
}

fn upsert_chapter(connection: &Connection, chapter: &ChapterRecord) -> Result<(), String> {
    connection
        .execute(
            "
            INSERT INTO chapter (id, manga_id, title, chapter_index, source_id, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(id) DO UPDATE SET
                manga_id = excluded.manga_id,
                title = excluded.title,
                chapter_index = excluded.chapter_index,
                source_id = excluded.source_id,
                updated_at = excluded.updated_at
            ",
            params![
                chapter.id,
                chapter.manga_id,
                chapter.title,
                chapter.index,
                chapter.source.id,
                chapter.created_at,
                chapter.updated_at
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert chapter: {error}"))
}

fn upsert_book_hierarchy_from_chapter(
    connection: &Connection,
    chapter: &ChapterRecord,
) -> Result<(), String> {
    let book_id = book_id_from_chapter_id(&chapter.id);
    let release_id = release_id_from_chapter_id(&chapter.id);

    connection
        .execute(
            "
            INSERT INTO book (
                id, series_id, legacy_chapter_id, title, book_index, source_id, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            ON CONFLICT(id) DO UPDATE SET
                series_id = excluded.series_id,
                legacy_chapter_id = excluded.legacy_chapter_id,
                title = excluded.title,
                book_index = excluded.book_index,
                source_id = excluded.source_id,
                updated_at = excluded.updated_at
            ",
            params![
                book_id,
                series_id_from_manga_id(&chapter.manga_id),
                chapter.id,
                chapter.title,
                chapter.index,
                chapter.source.id,
                chapter.created_at,
                chapter.updated_at,
            ],
        )
        .map_err(|error| format!("Failed to upsert book compatibility record: {error}"))?;

    connection
        .execute(
            "
            INSERT INTO \"release\" (
                id, book_id, title, source_id, is_preferred, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, 1, ?5, ?6)
            ON CONFLICT(id) DO UPDATE SET
                book_id = excluded.book_id,
                title = excluded.title,
                source_id = excluded.source_id,
                is_preferred = excluded.is_preferred,
                updated_at = excluded.updated_at
            ",
            params![
                release_id,
                book_id,
                chapter.title,
                chapter.source.id,
                chapter.created_at,
                chapter.updated_at,
            ],
        )
        .map_err(|error| format!("Failed to upsert release compatibility record: {error}"))?;

    connection
        .execute(
            "
            INSERT INTO asset (id, release_id, source_id, kind, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(id) DO UPDATE SET
                release_id = excluded.release_id,
                source_id = excluded.source_id,
                kind = excluded.kind,
                updated_at = excluded.updated_at
            ",
            params![
                asset_id_from_chapter_id(&chapter.id),
                release_id,
                chapter.source.id,
                asset_kind_from_source_kind(&chapter.source.kind),
                chapter.created_at,
                chapter.updated_at,
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert asset compatibility record: {error}"))
}

fn upsert_page(connection: &Connection, page: &PageRecord) -> Result<(), String> {
    let resource_json = serialize_json(&page.resource)?;
    connection
        .execute(
            "
            INSERT INTO page (
                id, chapter_id, page_index, resource_json, display_name, width, height, asset_id
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            ON CONFLICT(id) DO UPDATE SET
                chapter_id = excluded.chapter_id,
                page_index = excluded.page_index,
                resource_json = excluded.resource_json,
                display_name = excluded.display_name,
                width = excluded.width,
                height = excluded.height,
                asset_id = excluded.asset_id
            ",
            params![
                page.id,
                page.chapter_id,
                page.index,
                resource_json,
                page.display_name,
                page.width,
                page.height,
                asset_id_from_chapter_id(&page.chapter_id),
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert page: {error}"))
}

fn upsert_library_item(connection: &Connection, item: &LibraryItemRecord) -> Result<(), String> {
    let tags_json = serialize_json(&item.tags)?;
    connection
        .execute(
            "
            INSERT INTO library_item (
                id, manga_id, title, favorite, tags_json, rating, last_read_at, created_at, updated_at,
                series_id
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
            ON CONFLICT(id) DO UPDATE SET
                manga_id = excluded.manga_id,
                title = excluded.title,
                favorite = excluded.favorite,
                tags_json = excluded.tags_json,
                rating = excluded.rating,
                last_read_at = excluded.last_read_at,
                updated_at = excluded.updated_at,
                series_id = excluded.series_id
            ",
            params![
                item.id,
                item.manga_id,
                item.title,
                bool_to_i64(item.favorite),
                tags_json,
                item.rating,
                item.last_read_at,
                item.created_at,
                item.updated_at,
                series_id_from_manga_id(&item.manga_id),
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert library item: {error}"))
}

fn get_library_snapshot(
    connection: &Connection,
    manga_id: &str,
) -> Result<Option<LibrarySnapshot>, String> {
    let manga = get_manga(connection, manga_id)?;
    let Some(manga) = manga else {
        return Ok(None);
    };

    let source = manga.source.clone();
    let chapters = get_chapters(connection, manga_id)?;
    let mut pages = Vec::new();
    for chapter in &chapters {
        pages.extend(get_pages(connection, &chapter.id)?);
    }
    let library_item = get_library_item(connection, manga_id)?;

    let mut snapshot = LibrarySnapshot {
        source,
        manga,
        chapters,
        pages,
        library_item,
        identity: None,
    };
    snapshot.identity = Some(content_identity_from_snapshot(&snapshot));

    Ok(Some(snapshot))
}

fn get_manga(connection: &Connection, manga_id: &str) -> Result<Option<MangaRecord>, String> {
    connection
        .query_row(
            "
            SELECT
                manga.id,
                manga.title,
                manga.authors_json,
                manga.status,
                manga.created_at,
                manga.updated_at,
                source.id,
                source.kind,
                source.name
            FROM manga
            INNER JOIN source ON source.id = manga.source_id
            WHERE manga.id = ?1
            ",
            params![manga_id],
            |row| {
                let authors_json: String = row.get(2)?;
                Ok(MangaRecord {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    authors: deserialize_json(&authors_json).map_err(json_error_to_sql)?,
                    status: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                    source: SourceRef {
                        id: row.get(6)?,
                        kind: row.get(7)?,
                        name: row.get(8)?,
                    },
                })
            },
        )
        .optional()
        .map_err(|error| format!("Failed to read manga: {error}"))
}

fn get_chapters(connection: &Connection, manga_id: &str) -> Result<Vec<ChapterRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                chapter.id,
                chapter.manga_id,
                chapter.title,
                chapter.chapter_index,
                chapter.created_at,
                chapter.updated_at,
                source.id,
                source.kind,
                source.name
            FROM chapter
            INNER JOIN source ON source.id = chapter.source_id
            WHERE chapter.manga_id = ?1
            ORDER BY chapter.chapter_index ASC
            ",
        )
        .map_err(|error| format!("Failed to prepare chapter query: {error}"))?;

    let rows = statement
        .query_map(params![manga_id], |row| {
            Ok(ChapterRecord {
                id: row.get(0)?,
                manga_id: row.get(1)?,
                title: row.get(2)?,
                index: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                source: SourceRef {
                    id: row.get(6)?,
                    kind: row.get(7)?,
                    name: row.get(8)?,
                },
            })
        })
        .map_err(|error| format!("Failed to read chapters: {error}"))?;

    collect_rows(rows, "chapter")
}

fn get_pages(connection: &Connection, chapter_id: &str) -> Result<Vec<PageRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT id, chapter_id, page_index, resource_json, display_name, width, height
            FROM page
            WHERE chapter_id = ?1
            ORDER BY page_index ASC
            ",
        )
        .map_err(|error| format!("Failed to prepare page query: {error}"))?;

    let rows = statement
        .query_map(params![chapter_id], |row| {
            let resource_json: String = row.get(3)?;
            Ok(PageRecord {
                id: row.get(0)?,
                chapter_id: row.get(1)?,
                index: row.get(2)?,
                resource: deserialize_json(&resource_json).map_err(json_error_to_sql)?,
                display_name: row.get(4)?,
                width: row.get(5)?,
                height: row.get(6)?,
            })
        })
        .map_err(|error| format!("Failed to read pages: {error}"))?;

    collect_rows(rows, "page")
}

fn get_library_item(connection: &Connection, manga_id: &str) -> Result<LibraryItemRecord, String> {
    connection
        .query_row(
            "
            SELECT id, manga_id, title, favorite, tags_json, rating, last_read_at, created_at, updated_at
            FROM library_item
            WHERE manga_id = ?1
            ",
            params![manga_id],
            |row| {
                let tags_json: String = row.get(4)?;
                let favorite: i64 = row.get(3)?;
                Ok(LibraryItemRecord {
                    id: row.get(0)?,
                    manga_id: row.get(1)?,
                    title: row.get(2)?,
                    favorite: favorite != 0,
                    tags: deserialize_json(&tags_json).map_err(json_error_to_sql)?,
                    rating: row.get(5)?,
                    last_read_at: row.get(6)?,
                    created_at: row.get(7)?,
                    updated_at: row.get(8)?,
                })
            },
        )
        .map_err(|error| format!("Failed to read library item: {error}"))
}

fn list_library_items(connection: &Connection) -> Result<Vec<LibraryItemRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT id, manga_id, title, favorite, tags_json, rating, last_read_at, created_at, updated_at
            FROM library_item
            ORDER BY updated_at DESC, title ASC
            ",
        )
        .map_err(|error| format!("Failed to prepare library item query: {error}"))?;

    let rows = statement
        .query_map([], |row| {
            let tags_json: String = row.get(4)?;
            let favorite: i64 = row.get(3)?;

            Ok(LibraryItemRecord {
                id: row.get(0)?,
                manga_id: row.get(1)?,
                title: row.get(2)?,
                favorite: favorite != 0,
                tags: deserialize_json(&tags_json).map_err(json_error_to_sql)?,
                rating: row.get(5)?,
                last_read_at: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })
        .map_err(|error| format!("Failed to read library items: {error}"))?;

    collect_rows(rows, "library item")
}

fn upsert_reading_progress(
    connection: &mut Connection,
    progress: &ReadingProgressRecord,
) -> Result<(), String> {
    let transaction = connection
        .transaction()
        .map_err(|error| format!("Failed to start database transaction: {error}"))?;

    transaction
        .execute(
            "
            INSERT INTO reading_progress (
                chapter_id, page_id, page_index, page_count, completed, updated_at, release_id
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(chapter_id) DO UPDATE SET
                page_id = excluded.page_id,
                page_index = excluded.page_index,
                page_count = excluded.page_count,
                completed = excluded.completed,
                updated_at = excluded.updated_at,
                release_id = excluded.release_id
            ",
            params![
                progress.chapter_id,
                progress.page_id,
                progress.page_index,
                progress.page_count,
                bool_to_i64(progress.completed),
                progress.updated_at,
                release_id_from_chapter_id(&progress.chapter_id),
            ],
        )
        .map_err(|error| format!("Failed to upsert reading progress: {error}"))?;

    transaction
        .commit()
        .map_err(|error| format!("Failed to commit reading progress: {error}"))
}

fn get_reading_progress(
    connection: &Connection,
    chapter_id: &str,
) -> Result<Option<ReadingProgressRecord>, String> {
    connection
        .query_row(
            "
            SELECT chapter_id, page_id, page_index, page_count, completed, updated_at
            FROM reading_progress
            WHERE chapter_id = ?1
            ",
            params![chapter_id],
            |row| {
                let completed: i64 = row.get(4)?;
                Ok(ReadingProgressRecord {
                    chapter_id: row.get(0)?,
                    page_id: row.get(1)?,
                    page_index: row.get(2)?,
                    page_count: row.get(3)?,
                    completed: completed != 0,
                    updated_at: row.get(5)?,
                })
            },
        )
        .optional()
        .map_err(|error| format!("Failed to read reading progress: {error}"))
}

pub(super) fn content_identity_from_snapshot(snapshot: &LibrarySnapshot) -> ContentIdentityRecord {
    let series = SeriesRecord {
        id: series_id_from_manga_id(&snapshot.manga.id),
        title: snapshot.manga.title.clone(),
        authors: snapshot.manga.authors.clone(),
        status: snapshot.manga.status.clone(),
        source: snapshot.manga.source.clone(),
        created_at: snapshot.manga.created_at.clone(),
        updated_at: snapshot.manga.updated_at.clone(),
    };
    let books = snapshot
        .chapters
        .iter()
        .map(|chapter| BookRecord {
            id: book_id_from_chapter_id(&chapter.id),
            series_id: series.id.clone(),
            title: chapter.title.clone(),
            index: chapter.index,
            source: chapter.source.clone(),
            created_at: chapter.created_at.clone(),
            updated_at: chapter.updated_at.clone(),
        })
        .collect();
    let releases = snapshot
        .chapters
        .iter()
        .map(|chapter| ReleaseRecord {
            id: release_id_from_chapter_id(&chapter.id),
            book_id: book_id_from_chapter_id(&chapter.id),
            title: chapter.title.clone(),
            source: chapter.source.clone(),
            preferred: true,
            created_at: chapter.created_at.clone(),
            updated_at: chapter.updated_at.clone(),
        })
        .collect();
    let assets = snapshot
        .chapters
        .iter()
        .map(|chapter| AssetRecord {
            id: asset_id_from_chapter_id(&chapter.id),
            release_id: release_id_from_chapter_id(&chapter.id),
            source: chapter.source.clone(),
            kind: asset_kind_from_source_kind(&chapter.source.kind).to_string(),
            created_at: chapter.created_at.clone(),
            updated_at: chapter.updated_at.clone(),
        })
        .collect();

    ContentIdentityRecord {
        series,
        books,
        releases,
        assets,
    }
}

fn series_id_from_manga_id(manga_id: &str) -> String {
    compatibility_id(manga_id, "manga:", "series:", "series:legacy:", "")
}

fn book_id_from_chapter_id(chapter_id: &str) -> String {
    compatibility_id(chapter_id, "chapter:", "book:", "book:legacy:", "")
}

fn release_id_from_chapter_id(chapter_id: &str) -> String {
    compatibility_id(
        chapter_id,
        "chapter:",
        "release:",
        "release:legacy:",
        ":default",
    )
}

fn asset_id_from_chapter_id(chapter_id: &str) -> String {
    compatibility_id(
        chapter_id,
        "chapter:",
        "asset:",
        "asset:legacy:",
        ":default",
    )
}

fn asset_kind_from_source_kind(source_kind: &str) -> &'static str {
    match source_kind {
        "local-folder" => "folder",
        "local-archive" => "archive",
        "generated" => "generated",
        _ => "remote",
    }
}

fn compatibility_id(
    legacy_id: &str,
    legacy_prefix: &str,
    target_prefix: &str,
    fallback_prefix: &str,
    suffix: &str,
) -> String {
    legacy_id.strip_prefix(legacy_prefix).map_or_else(
        || format!("{fallback_prefix}{legacy_id}{suffix}"),
        |identity| format!("{target_prefix}{identity}{suffix}"),
    )
}

fn serialize_json<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|error| format!("Failed to serialize JSON field: {error}"))
}

fn deserialize_json<T: for<'de> Deserialize<'de>>(value: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(value)
}

fn json_error_to_sql(error: serde_json::Error) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(Box::new(error))
}

fn collect_rows<T>(
    rows: rusqlite::MappedRows<'_, impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>>,
    label: &str,
) -> Result<Vec<T>, String> {
    rows.collect::<rusqlite::Result<Vec<T>>>()
        .map_err(|error| format!("Failed to collect {label} rows: {error}"))
}

fn bool_to_i64(value: bool) -> i64 {
    if value {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_schema_once() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("library.sqlite3");

        let first = initialize_database(&path).expect("first init");
        let second = initialize_database(&path).expect("second init");

        assert_eq!(first.schema_version, 2);
        assert_eq!(second.schema_version, 2);
        assert!(path.exists());
    }

    #[test]
    fn migrates_v1_content_to_the_target_hierarchy_without_data_loss() {
        let connection = Connection::open_in_memory().expect("database");
        connection
            .execute_batch("PRAGMA foreign_keys = ON;")
            .expect("foreign keys");
        apply_schema_v1(&connection).expect("v1 schema");
        insert_v1_fixture(&connection);

        ensure_schema(&connection).expect("v2 migration");

        assert_eq!(current_schema_version(&connection).expect("version"), 2);
        assert_eq!(table_count(&connection, "manga"), 1);
        assert_eq!(table_count(&connection, "chapter"), 1);
        assert_eq!(table_count(&connection, "page"), 1);
        assert_eq!(table_count(&connection, "library_item"), 1);
        assert_eq!(table_count(&connection, "reading_progress"), 1);

        let migrated = connection
            .query_row(
                "
                SELECT
                    series.id,
                    book.id,
                    \"release\".id,
                    asset.id,
                    page.asset_id,
                    library_item.series_id,
                    reading_progress.release_id,
                    asset.kind
                FROM series
                INNER JOIN book ON book.series_id = series.id
                INNER JOIN \"release\" ON \"release\".book_id = book.id
                INNER JOIN asset ON asset.release_id = \"release\".id
                INNER JOIN page ON page.chapter_id = book.legacy_chapter_id
                INNER JOIN library_item ON library_item.manga_id = series.legacy_manga_id
                INNER JOIN reading_progress ON reading_progress.chapter_id = book.legacy_chapter_id
                ",
                [],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, String>(7)?,
                    ))
                },
            )
            .expect("migrated identity");

        assert_eq!(
            migrated,
            (
                "series:one".to_string(),
                "book:one".to_string(),
                "release:one:default".to_string(),
                "asset:one:default".to_string(),
                "asset:one:default".to_string(),
                "series:one".to_string(),
                "release:one:default".to_string(),
                "folder".to_string(),
            )
        );
    }

    #[test]
    fn v1_to_v2_migration_is_idempotent() {
        let connection = Connection::open_in_memory().expect("database");
        apply_schema_v1(&connection).expect("v1 schema");
        insert_v1_fixture(&connection);

        ensure_schema(&connection).expect("first migration");
        ensure_schema(&connection).expect("second migration");

        assert_eq!(table_count(&connection, "series"), 1);
        assert_eq!(table_count(&connection, "book"), 1);
        assert_eq!(table_count(&connection, "release"), 1);
        assert_eq!(table_count(&connection, "asset"), 1);
    }

    #[test]
    fn failed_v2_migration_rolls_back_partial_schema_changes() {
        let connection = Connection::open_in_memory().expect("database");
        apply_schema_v1(&connection).expect("v1 schema");
        connection
            .execute("CREATE INDEX idx_page_asset_order ON page(page_index)", [])
            .expect("conflicting late migration index");

        let error = ensure_schema(&connection).expect_err("migration must fail");

        assert!(error.contains("schema v2"));
        assert_eq!(current_schema_version(&connection).expect("version"), 1);
        assert!(!table_exists(&connection, "series"));
        assert!(!table_exists(&connection, "book"));
        assert!(!column_exists(&connection, "page", "asset_id"));
    }

    #[test]
    fn upserts_and_reads_library_snapshot() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("library.sqlite3");
        let mut connection = open_database(&path).expect("database");
        let snapshot = fixture_snapshot();

        upsert_library_snapshot(&mut connection, &snapshot).expect("upsert snapshot");
        let stored = get_library_snapshot(&connection, "manga:one")
            .expect("read snapshot")
            .expect("snapshot exists");

        assert_eq!(stored, snapshot);
    }

    #[test]
    fn compatibility_writes_keep_the_target_hierarchy_in_sync() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("library.sqlite3");
        let mut connection = open_database(&path).expect("database");
        let snapshot = fixture_snapshot();

        upsert_library_snapshot(&mut connection, &snapshot).expect("upsert snapshot");

        assert_eq!(table_count(&connection, "series"), 1);
        assert_eq!(table_count(&connection, "book"), 1);
        assert_eq!(table_count(&connection, "release"), 1);
        assert_eq!(table_count(&connection, "asset"), 1);
        assert_eq!(
            connection
                .query_row(
                    "SELECT asset_id FROM page WHERE id = 'page:one'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .expect("page asset"),
            "asset:one:default"
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT series_id FROM library_item WHERE id = 'library-item:one'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .expect("library series"),
            "series:one"
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT kind FROM asset WHERE id = 'asset:one:default'",
                    [],
                    |row| { row.get::<_, String>(0) }
                )
                .expect("asset kind"),
            "folder"
        );
    }

    #[test]
    fn upserts_and_reads_reading_progress() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("library.sqlite3");
        let mut connection = open_database(&path).expect("database");
        let snapshot = fixture_snapshot();
        upsert_library_snapshot(&mut connection, &snapshot).expect("upsert snapshot");
        let progress = ReadingProgressRecord {
            chapter_id: "chapter:one".to_string(),
            page_id: Some("page:one".to_string()),
            page_index: 0,
            page_count: 1,
            completed: false,
            updated_at: "2026-06-13T12:00:00Z".to_string(),
        };

        upsert_reading_progress(&mut connection, &progress).expect("upsert progress");
        let stored = get_reading_progress(&connection, "chapter:one")
            .expect("read progress")
            .expect("progress exists");

        assert_eq!(stored, progress);
        assert_eq!(
            connection
                .query_row(
                    "SELECT release_id FROM reading_progress WHERE chapter_id = 'chapter:one'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .expect("progress release"),
            "release:one:default"
        );
    }

    #[test]
    fn lists_library_items() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("library.sqlite3");
        let mut connection = open_database(&path).expect("database");
        let snapshot = fixture_snapshot();

        upsert_library_snapshot(&mut connection, &snapshot).expect("upsert snapshot");
        let items = list_library_items(&connection).expect("list items");

        assert_eq!(items, vec![snapshot.library_item]);
    }

    fn insert_v1_fixture(connection: &Connection) {
        let snapshot = fixture_snapshot();
        let chapter = &snapshot.chapters[0];
        let page = &snapshot.pages[0];
        let item = &snapshot.library_item;

        connection
            .execute(
                "INSERT INTO source (id, kind, name) VALUES (?1, ?2, ?3)",
                params![
                    snapshot.source.id,
                    snapshot.source.kind,
                    snapshot.source.name
                ],
            )
            .expect("source");
        connection
            .execute(
                "
                INSERT INTO manga (id, title, authors_json, status, source_id, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                ",
                params![
                    snapshot.manga.id,
                    snapshot.manga.title,
                    serialize_json(&snapshot.manga.authors).expect("authors"),
                    snapshot.manga.status,
                    snapshot.manga.source.id,
                    snapshot.manga.created_at,
                    snapshot.manga.updated_at,
                ],
            )
            .expect("manga");
        connection
            .execute(
                "
                INSERT INTO chapter (id, manga_id, title, chapter_index, source_id, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                ",
                params![
                    chapter.id,
                    chapter.manga_id,
                    chapter.title,
                    chapter.index,
                    chapter.source.id,
                    chapter.created_at,
                    chapter.updated_at,
                ],
            )
            .expect("chapter");
        connection
            .execute(
                "
                INSERT INTO page (id, chapter_id, page_index, resource_json, display_name, width, height)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                ",
                params![
                    page.id,
                    page.chapter_id,
                    page.index,
                    serialize_json(&page.resource).expect("resource"),
                    page.display_name,
                    page.width,
                    page.height,
                ],
            )
            .expect("page");
        connection
            .execute(
                "
                INSERT INTO library_item (
                    id, manga_id, title, favorite, tags_json, rating, last_read_at, created_at, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                ",
                params![
                    item.id,
                    item.manga_id,
                    item.title,
                    bool_to_i64(item.favorite),
                    serialize_json(&item.tags).expect("tags"),
                    item.rating,
                    item.last_read_at,
                    item.created_at,
                    item.updated_at,
                ],
            )
            .expect("library item");
        connection
            .execute(
                "
                INSERT INTO reading_progress (
                    chapter_id, page_id, page_index, page_count, completed, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                ",
                params![
                    chapter.id,
                    page.id,
                    page.index,
                    1,
                    0,
                    snapshot.manga.updated_at,
                ],
            )
            .expect("reading progress");
    }

    fn table_count(connection: &Connection, table: &str) -> i64 {
        connection
            .query_row(&format!("SELECT COUNT(*) FROM \"{table}\""), [], |row| {
                row.get(0)
            })
            .expect("table count")
    }

    fn table_exists(connection: &Connection, table: &str) -> bool {
        connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
                params![table],
                |row| row.get(0),
            )
            .expect("table exists")
    }

    fn column_exists(connection: &Connection, table: &str, column: &str) -> bool {
        let mut statement = connection
            .prepare(&format!("PRAGMA table_info(\"{table}\")"))
            .expect("table info");
        let exists = statement
            .query_map([], |row| row.get::<_, String>(1))
            .expect("columns")
            .any(|name| name.expect("column") == column);
        exists
    }

    fn fixture_snapshot() -> LibrarySnapshot {
        let source = SourceRef {
            id: "source:local".to_string(),
            kind: "local-folder".to_string(),
            name: "Local".to_string(),
        };
        let created_at = "2026-06-13T12:00:00Z".to_string();

        let mut snapshot = LibrarySnapshot {
            source: source.clone(),
            manga: MangaRecord {
                id: "manga:one".to_string(),
                title: "One".to_string(),
                authors: vec!["A. Writer".to_string()],
                status: "ongoing".to_string(),
                source: source.clone(),
                created_at: created_at.clone(),
                updated_at: created_at.clone(),
            },
            chapters: vec![ChapterRecord {
                id: "chapter:one".to_string(),
                manga_id: "manga:one".to_string(),
                title: "Chapter 1".to_string(),
                index: 0,
                source: source.clone(),
                created_at: created_at.clone(),
                updated_at: created_at.clone(),
            }],
            pages: vec![PageRecord {
                id: "page:one".to_string(),
                chapter_id: "chapter:one".to_string(),
                index: 0,
                resource: PageResource {
                    kind: "file".to_string(),
                    path: Some("D:/library/one/001.png".to_string()),
                    archive_path: None,
                    entry_path: None,
                    url: None,
                    key: None,
                },
                display_name: "001.png".to_string(),
                width: Some(1200),
                height: Some(1800),
            }],
            library_item: LibraryItemRecord {
                id: "library-item:one".to_string(),
                manga_id: "manga:one".to_string(),
                title: "One".to_string(),
                favorite: true,
                tags: vec!["demo".to_string()],
                rating: Some(4.5),
                last_read_at: None,
                created_at: created_at.clone(),
                updated_at: created_at,
            },
            identity: None,
        };
        snapshot.identity = Some(content_identity_from_snapshot(&snapshot));
        snapshot
    }
}
